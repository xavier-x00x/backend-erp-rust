use crate::{
    cqrs::commands::create_stock_transfer::{
        CreateStockTransferCommand, CreateStockTransferHandler, CreateStockTransferItemInput,
    },
    domain::stock_transfer_planning::StockTransferPlanning,
    ports::{
        stock_transfer_planning_repository::StockTransferPlanningRepository,
        stock_transfer_repository::StockTransferRepository,
        warehouse_repository::WarehouseRepository,
    },
};
use bigdecimal::ToPrimitive;
use jiff::Timestamp;
use shared::{error::AppError, uow::UnitOfWork};
use std::collections::BTreeMap;
use system::ports::number_sequence_repository::NumberSequenceRepository;
use uuid::Uuid;

pub struct ApproveStockTransferPlanningCommand {
    pub plan_ids: Vec<Uuid>,
    pub driver_name: Option<String>,
    pub vehicle_number: Option<String>,
    pub notes: Option<String>,
    pub user_id: Option<Uuid>,
}

pub struct ApproveStockTransferPlanningHandler<'a> {
    repo: &'a dyn StockTransferPlanningRepository,
    transfer_repo: &'a dyn StockTransferRepository,
    warehouse_repo: &'a dyn WarehouseRepository,
    number_seq_repo: &'a dyn NumberSequenceRepository,
}

impl<'a> ApproveStockTransferPlanningHandler<'a> {
    pub fn new(
        repo: &'a dyn StockTransferPlanningRepository,
        transfer_repo: &'a dyn StockTransferRepository,
        warehouse_repo: &'a dyn WarehouseRepository,
        number_seq_repo: &'a dyn NumberSequenceRepository,
    ) -> Self {
        Self {
            repo,
            transfer_repo,
            warehouse_repo,
            number_seq_repo,
        }
    }

    /// Setujui rencana dalam satu transaksi.
    ///
    /// Rencana dikelompokkan per gudang asal dan tujuan. Satu surat jalan dibuat
    /// untuk setiap kelompok. Baris rencana dikunci, jadi approve kedua kali
    /// tidak membuat surat jalan baru.
    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: ApproveStockTransferPlanningCommand,
    ) -> Result<Vec<Uuid>, AppError> {
        let plans = self.repo.find_by_ids_for_update(uow, &cmd.plan_ids).await?;
        if plans.is_empty() {
            return Err(AppError::not_found("rencana mutasi DC tidak ditemukan"));
        }
        let pending: Vec<StockTransferPlanning> = plans
            .into_iter()
            .filter(|p| p.status == "PENDING")
            .collect();
        if pending.is_empty() {
            return Err(AppError::conflict(
                "tidak ada rencana mutasi DC yang menunggu",
            ));
        }

        let mut groups: BTreeMap<(Uuid, Uuid), Vec<StockTransferPlanning>> = BTreeMap::new();
        for plan in pending {
            groups
                .entry((plan.source_warehouse_id, plan.destination_warehouse_id))
                .or_default()
                .push(plan);
        }

        let now = Timestamp::now();
        let mut transfer_ids = Vec::new();

        for ((source_id, destination_id), items) in groups {
            let mut transfer_items = Vec::with_capacity(items.len());
            for item in &items {
                let qty = item.transfer_qty.to_f64().unwrap_or(0.0).round() as i32;
                if qty <= 0 {
                    continue;
                }
                transfer_items.push(CreateStockTransferItemInput {
                    product_id: item.product_id,
                    product_name: item.product_name.clone(),
                    uom_id: item.uom_id,
                    uom_code: item.uom_code.clone(),
                    qty_requested: bigdecimal::BigDecimal::from(qty),
                    qty_sent: bigdecimal::BigDecimal::from(qty),
                    notes: None,
                });
            }
            if transfer_items.is_empty() {
                continue;
            }

            let notes = cmd
                .notes
                .clone()
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| format!("Dibuat dari rencana mutasi DC ({} item)", items.len()));

            let transfer = CreateStockTransferHandler::new(
                self.transfer_repo,
                self.warehouse_repo,
                self.number_seq_repo,
            )
            .handle(
                uow,
                CreateStockTransferCommand {
                    from_warehouse_id: source_id,
                    to_warehouse_id: destination_id,
                    transfer_date: now,
                    driver_name: cmd.driver_name.clone(),
                    vehicle_number: cmd.vehicle_number.clone(),
                    notes: Some(notes),
                    items: transfer_items,
                },
            )
            .await?;

            for mut plan in items {
                plan.approve(cmd.user_id, transfer.id, now)
                    .map_err(|e| AppError::conflict(e.to_string()))?;
                self.repo.update_in_uow(uow, &plan).await?;
            }

            transfer_ids.push(transfer.id);
        }

        Ok(transfer_ids)
    }
}
