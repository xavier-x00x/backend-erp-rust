use crate::{
    domain::stock_transfer::{STATUS_CANCELLED, STATUS_RECEIVED, STATUS_SHIPPED},
    ports::{
        inventory_stock_repository::InventoryStockRepository,
        stock_transfer_repository::StockTransferRepository,
    },
};
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

pub struct CancelStockTransferCommand {
    pub transfer_id: Uuid,
    pub user_id: Option<Uuid>,
}

pub struct CancelStockTransferHandler<'a> {
    transfer_repo: &'a dyn StockTransferRepository,
    stock_repo: &'a dyn InventoryStockRepository,
}

impl<'a> CancelStockTransferHandler<'a> {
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
        cmd: CancelStockTransferCommand,
    ) -> Result<(), AppError> {
        let mut transfer = self
            .transfer_repo
            .find_by_id(cmd.transfer_id)
            .await?
            .ok_or_else(|| AppError::not_found("surat jalan tidak ditemukan"))?;

        if transfer.status == STATUS_RECEIVED {
            return Err(AppError::conflict(
                "surat jalan yang sudah diterima tidak dapat dibatalkan",
            ));
        }
        if transfer.status == STATUS_CANCELLED {
            return Err(AppError::conflict(
                "surat jalan sudah dibatalkan sebelumnya",
            ));
        }

        if transfer.status == STATUS_SHIPPED {
            for item in &transfer.items {
                if item.qty_sent > 0 {
                    let source_price = self
                        .stock_repo
                        .find_by_warehouse_and_product(transfer.from_warehouse_id, item.product_id)
                        .await?
                        .map(|s| s.average_buy_price)
                        .unwrap_or_default();
                    self.stock_repo
                        .update_stock(
                            uow,
                            transfer.from_warehouse_id,
                            item.product_id,
                            bigdecimal::BigDecimal::from(item.qty_sent),
                            source_price,
                        )
                        .await?;
                }
            }
        }

        let now = jiff::Timestamp::now();
        transfer.status = STATUS_CANCELLED.to_string();
        transfer.updated_at = now;

        self.transfer_repo.update(uow, &transfer).await?;
        Ok(())
    }
}
