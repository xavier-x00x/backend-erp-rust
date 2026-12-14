use crate::{
    domain::stock_opname::StockOpname,
    ports::{stock_opname_repository::StockOpnameRepository, stock_repository::StockRepository},
};
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

pub struct ApproveStockOpnameCommand {
    pub opname_id: Uuid,
    pub checked_by: Option<Uuid>,
}

pub struct ApproveStockOpnameHandler<'a> {
    opname_repo: &'a dyn StockOpnameRepository,
    stock_repo: &'a dyn StockRepository,
}

impl<'a> ApproveStockOpnameHandler<'a> {
    pub fn new(
        opname_repo: &'a dyn StockOpnameRepository,
        stock_repo: &'a dyn StockRepository,
    ) -> Self {
        Self {
            opname_repo,
            stock_repo,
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

        use bigdecimal::{RoundingMode, ToPrimitive};
        if item.variance > 0 {
            let units = item
                .variance
                .with_scale_round(0, RoundingMode::HalfUp)
                .to_i32()
                .ok_or_else(|| AppError::Internal(anyhow::anyhow!("kuantitas terlalu besar")))?;
            if units > 0 {
                self.stock_repo
                    .add_stock(uow, item.product_id, units)
                    .await?;
            }
        } else if item.variance < 0 {
            let units = (-&item.variance)
                .with_scale_round(0, RoundingMode::HalfUp)
                .to_i32()
                .ok_or_else(|| AppError::Internal(anyhow::anyhow!("kuantitas terlalu besar")))?;
            if units > 0 {
                self.stock_repo
                    .reduce_stock(uow, item.product_id, units)
                    .await?;
            }
        }

        item.approve(cmd.checked_by)
            .map_err(|e| AppError::conflict(e.to_string()))?;
        self.opname_repo.update(uow, &item).await?;

        Ok(item)
    }
}
