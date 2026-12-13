use crate::{
    domain::stock_transfer::{STATUS_DRAFT, STATUS_SHIPPED, StockTransfer},
    ports::{
        inventory_stock_repository::InventoryStockRepository,
        stock_transfer_repository::StockTransferRepository,
    },
};
use bigdecimal::BigDecimal;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

pub struct ShipStockTransferItemInput {
    pub product_id: Uuid,
    pub qty_sent: BigDecimal,
    pub notes: Option<String>,
}

pub struct ShipStockTransferCommand {
    pub transfer_id: Uuid,
    pub driver_name: Option<String>,
    pub vehicle_number: Option<String>,
    pub notes: Option<String>,
    pub user_id: Option<Uuid>,
    pub items: Vec<ShipStockTransferItemInput>,
}

pub struct ShipStockTransferHandler<'a> {
    transfer_repo: &'a dyn StockTransferRepository,
    stock_repo: &'a dyn InventoryStockRepository,
}

impl<'a> ShipStockTransferHandler<'a> {
    pub fn new(
        transfer_repo: &'a dyn StockTransferRepository,
        stock_repo: &'a dyn InventoryStockRepository,
    ) -> Self {
        Self {
            transfer_repo,
            stock_repo,
        }
    }

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: ShipStockTransferCommand,
    ) -> Result<StockTransfer, AppError> {
        let mut transfer = self
            .transfer_repo
            .find_by_id(cmd.transfer_id)
            .await?
            .ok_or_else(|| AppError::not_found("surat jalan tidak ditemukan"))?;

        if transfer.status != STATUS_DRAFT {
            return Err(AppError::conflict(format!(
                "surat jalan status {} tidak dapat dikirim",
                transfer.status
            )));
        }

        if let Some(v) = cmd.driver_name.filter(|v| !v.is_empty()) {
            transfer.driver_name = Some(v);
        }
        if let Some(v) = cmd.vehicle_number.filter(|v| !v.is_empty()) {
            transfer.vehicle_number = Some(v);
        }
        if let Some(v) = cmd.notes.filter(|v| !v.is_empty()) {
            transfer.notes = Some(v);
        }

        if !cmd.items.is_empty() {
            let mut ship_map: std::collections::HashMap<Uuid, BigDecimal> =
                std::collections::HashMap::new();
            for it in &cmd.items {
                ship_map.insert(it.product_id, it.qty_sent.clone());
            }
            let mut notes_map: std::collections::HashMap<Uuid, Option<String>> =
                std::collections::HashMap::new();
            for it in &cmd.items {
                notes_map.insert(it.product_id, it.notes.clone());
            }
            for item in transfer.items.iter_mut() {
                if let Some(q) = ship_map.get(&item.product_id) {
                    item.qty_sent = q.clone();
                }
                if let Some(n) = notes_map.get(&item.product_id)
                    && n.is_some()
                {
                    item.notes = n.clone();
                }
            }
        }

        let now = jiff::Timestamp::now();
        for item in &transfer.items {
            if item.qty_sent <= 0 {
                continue;
            }
            let stock = self
                .stock_repo
                .find_by_warehouse_and_product(transfer.from_warehouse_id, item.product_id)
                .await?
                .ok_or_else(|| AppError::validation("stok tidak ditemukan di gudang asal"))?;
            let qty = stock.quantity;
            if qty < item.qty_sent {
                return Err(AppError::validation(format!(
                    "stok tidak mencukupi untuk {} (tersedia: {}, dikirim: {})",
                    item.product_name, qty, item.qty_sent
                )));
            }
        }

        for item in &transfer.items {
            if item.qty_sent <= 0 {
                continue;
            }
            self.stock_repo
                .deduct_stock(
                    uow,
                    transfer.from_warehouse_id,
                    item.product_id,
                    item.qty_sent.clone(),
                )
                .await?;
        }

        transfer.status = STATUS_SHIPPED.to_string();
        transfer.shipped_at = Some(now);
        transfer.shipped_by_id = cmd.user_id;
        transfer.updated_at = now;

        self.transfer_repo.update(uow, &transfer).await?;
        Ok(transfer)
    }
}
