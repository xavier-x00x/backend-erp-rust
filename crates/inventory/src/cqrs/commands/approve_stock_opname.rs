use crate::{
    domain::stock_opname::StockOpname,
    ports::{
        inventory_stock_repository::InventoryStockRepository,
        stock_opname_repository::StockOpnameRepository,
    },
};
use bigdecimal::BigDecimal;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

pub struct ApproveStockOpnameCommand {
    pub opname_id: Uuid,
    pub checked_by: Option<Uuid>,
}

pub struct ApproveStockOpnameHandler<'a> {
    opname_repo: &'a dyn StockOpnameRepository,
    inventory_repo: &'a dyn InventoryStockRepository,
}

impl<'a> ApproveStockOpnameHandler<'a> {
    pub fn new(
        opname_repo: &'a dyn StockOpnameRepository,
        inventory_repo: &'a dyn InventoryStockRepository,
    ) -> Self {
        Self {
            opname_repo,
            inventory_repo,
        }
    }

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: ApproveStockOpnameCommand,
    ) -> Result<StockOpname, AppError> {
        // Satu transaksi: kunci baris opname, ubah stok, lalu simpan status.
        let mut item = self
            .opname_repo
            .find_by_id_for_update(uow, cmd.opname_id)
            .await?
            .ok_or_else(|| AppError::not_found("stok opname tidak ditemukan"))?;

        if item.status != "pending" {
            return Err(AppError::conflict("stok opname sudah disetujui"));
        }

        if item.variance > 0 {
            self.inventory_repo
                .update_stock(
                    uow,
                    item.warehouse_id,
                    item.product_id,
                    item.variance.clone(),
                    BigDecimal::from(0),
                )
                .await?;
        } else if item.variance < 0 {
            self.inventory_repo
                .deduct_stock(uow, item.warehouse_id, item.product_id, -&item.variance)
                .await?;
        }

        item.approve(cmd.checked_by)
            .map_err(|e| AppError::conflict(e.to_string()))?;
        self.opname_repo.update(uow, &item).await?;

        Ok(item)
    }
}
