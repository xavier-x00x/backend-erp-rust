use crate::{
    domain::stock_transfer::{STATUS_DRAFT, StockTransfer, StockTransferItem, TYPE_STANDARD},
    ports::{
        stock_transfer_repository::StockTransferRepository,
        warehouse_repository::WarehouseRepository,
    },
};
use bigdecimal::BigDecimal;
use shared::{error::AppError, uow::UnitOfWork};
use system::ports::number_sequence_repository::NumberSequenceRepository;
use uuid::Uuid;

pub struct CreateStockTransferItemInput {
    pub product_id: Uuid,
    pub product_name: String,
    pub uom_id: Uuid,
    pub uom_code: String,
    pub qty_requested: BigDecimal,
    pub qty_sent: BigDecimal,
    pub notes: Option<String>,
}

pub struct CreateStockTransferCommand {
    pub from_warehouse_id: Uuid,
    pub to_warehouse_id: Uuid,
    pub transfer_date: jiff::Timestamp,
    pub driver_name: Option<String>,
    pub vehicle_number: Option<String>,
    pub notes: Option<String>,
    pub items: Vec<CreateStockTransferItemInput>,
}

pub struct CreateStockTransferHandler<'a> {
    transfer_repo: &'a dyn StockTransferRepository,
    warehouse_repo: &'a dyn WarehouseRepository,
    number_seq_repo: &'a dyn NumberSequenceRepository,
}

impl<'a> CreateStockTransferHandler<'a> {
    pub fn new(
        transfer_repo: &'a dyn StockTransferRepository,
        warehouse_repo: &'a dyn WarehouseRepository,
        number_seq_repo: &'a dyn NumberSequenceRepository,
    ) -> Self {
        Self {
            transfer_repo,
            warehouse_repo,
            number_seq_repo,
        }
    }

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: CreateStockTransferCommand,
    ) -> Result<StockTransfer, AppError> {
        if cmd.from_warehouse_id == cmd.to_warehouse_id {
            return Err(AppError::validation(
                "asal dan tujuan gudang tidak boleh sama",
            ));
        }
        let from_wh = self
            .warehouse_repo
            .find_by_id(cmd.from_warehouse_id)
            .await?
            .ok_or_else(|| AppError::not_found("gudang asal tidak ditemukan"))?;
        let _ = from_wh;
        let to_wh = self
            .warehouse_repo
            .find_by_id(cmd.to_warehouse_id)
            .await?
            .ok_or_else(|| AppError::not_found("gudang tujuan tidak ditemukan"))?;
        let _ = to_wh;

        if cmd.items.is_empty() {
            return Err(AppError::validation("items tidak boleh kosong"));
        }

        let now = jiff::Timestamp::now();
        let transfer_id = Uuid::now_v7();
        let period = now.strftime("%y%m").to_string();
        let seq = self
            .number_seq_repo
            .next_number(uow, "SJ", &period)
            .await
            .unwrap_or(0);
        let seq_str = format!("{:05}", seq);
        let transfer_number = if seq > 0 {
            format!("SJ/{}/{}", period, seq_str)
        } else {
            format!("SJ/{}/{}", period, &transfer_id.to_string()[..8])
        };

        let mut items = Vec::with_capacity(cmd.items.len());
        for it in cmd.items {
            items.push(StockTransferItem {
                id: Uuid::now_v7(),
                transfer_id,
                product_id: it.product_id,
                product_name: it.product_name,
                uom_id: it.uom_id,
                uom_code: it.uom_code,
                qty_requested: it.qty_requested,
                qty_sent: it.qty_sent,
                qty_received: BigDecimal::from(0),
                qty_damaged: BigDecimal::from(0),
                qty_lost: BigDecimal::from(0),
                qty_over: BigDecimal::from(0),
                expiry_date: None,
                batch_number: None,
                return_reason: None,
                notes: it.notes,
                created_at: now,
                updated_at: now,
            });
        }

        let transfer = StockTransfer::new_draft(
            transfer_id,
            transfer_number,
            cmd.from_warehouse_id,
            cmd.to_warehouse_id,
            cmd.transfer_date,
            cmd.driver_name,
            cmd.vehicle_number,
            cmd.notes,
            items,
            now,
        );
        // ensure transfer_type
        let mut transfer = transfer;
        transfer.transfer_type = TYPE_STANDARD.to_string();
        transfer.status = STATUS_DRAFT.to_string();

        self.transfer_repo.create(uow, &transfer).await?;
        Ok(transfer)
    }
}
