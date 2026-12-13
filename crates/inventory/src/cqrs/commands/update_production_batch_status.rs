use crate::{
    domain::production_batch::ProductionBatch,
    ports::{
        production_batch_repository::ProductionBatchRepository, stock_repository::StockRepository,
    },
};
use bigdecimal::{BigDecimal, RoundingMode, ToPrimitive};
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

pub struct UpdateProductionBatchStatusCommand {
    pub batch_id: Uuid,
    pub status: String,
    pub quantity_produced: Option<BigDecimal>,
}

pub struct UpdateProductionBatchStatusHandler<'a> {
    batch_repo: &'a dyn ProductionBatchRepository,
    stock_repo: &'a dyn StockRepository,
}

impl<'a> UpdateProductionBatchStatusHandler<'a> {
    pub fn new(
        batch_repo: &'a dyn ProductionBatchRepository,
        stock_repo: &'a dyn StockRepository,
    ) -> Self {
        Self {
            batch_repo,
            stock_repo,
        }
    }

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: UpdateProductionBatchStatusCommand,
    ) -> Result<ProductionBatch, AppError> {
        // Satu transaksi: kunci baris batch, konsumsi bahan, lalu simpan status.
        let mut batch = self
            .batch_repo
            .find_by_id_for_update(uow, cmd.batch_id)
            .await?
            .ok_or_else(|| AppError::not_found("batch produksi tidak ditemukan"))?;

        if let Some(qp) = cmd.quantity_produced.clone() {
            if qp < 0 {
                return Err(AppError::validation("kuantitas diproduksi tidak valid"));
            }
            batch.quantity_produced = qp;
        }

        batch
            .set_status(&cmd.status)
            .map_err(|e| AppError::conflict(e.to_string()))?;

        if cmd.status == "completed" {
            let outputs = self.batch_repo.list_outputs(uow, batch.id).await?;
            if outputs.is_empty() {
                // Batch lama tanpa baris output: pakai produk header.
                let produced = if batch.quantity_produced > 0 {
                    batch.quantity_produced.clone()
                } else {
                    batch.quantity_planned.clone()
                };
                self.consume_components(uow, batch.product_id, &produced)
                    .await?;
                self.stock_repo
                    .add_stock(uow, batch.product_id, to_stock_units(&produced)?)
                    .await?;
            } else {
                // Jumlah kiriman dari request dibagi ke output sesuai porsi rencana.
                let produced_per_output = match &cmd.quantity_produced {
                    Some(total) => allocate_produced(&outputs, total)?,
                    None => outputs
                        .iter()
                        .map(|output| {
                            if output.actual_qty > 0 {
                                output.actual_qty.clone()
                            } else {
                                output.planned_qty.clone()
                            }
                        })
                        .collect(),
                };

                let mut total_produced = BigDecimal::from(0);
                for (output, produced) in outputs.iter().zip(produced_per_output) {
                    // Simpan hasil pembagian agar actual_qty tiap output tercatat.
                    self.batch_repo
                        .set_output_actual_qty(uow, output.id, produced.clone())
                        .await?;
                    if produced <= 0 {
                        continue;
                    }
                    self.consume_components(uow, output.product_id, &produced)
                        .await?;
                    self.stock_repo
                        .add_stock(uow, output.product_id, to_stock_units(&produced)?)
                        .await?;
                    total_produced += produced;
                }
                if cmd.quantity_produced.is_none() {
                    batch.quantity_produced = total_produced;
                }
            }
        }

        self.batch_repo.update(uow, &batch).await?;
        Ok(batch)
    }

    /// Kurangi stok bahan sesuai BOM untuk satu produk output.
    async fn consume_components(
        &self,
        uow: &mut UnitOfWork<'_>,
        product_id: Uuid,
        produced: &BigDecimal,
    ) -> Result<(), AppError> {
        let components = self.batch_repo.list_components(uow, product_id).await?;
        for (component_id, comp_qty, scrap_pct) in components {
            let base = comp_qty * produced;
            let scrap_factor = BigDecimal::from(1) + scrap_pct / BigDecimal::from(100);
            let total = to_stock_units(&(base * scrap_factor))?;
            if total > 0 {
                self.stock_repo
                    .reduce_stock(uow, component_id, total)
                    .await?;
            }
        }
        Ok(())
    }
}

/// `products.stock_quantity` masih `INT`, jadi hasil pecahan dibulatkan.
fn to_stock_units(value: &BigDecimal) -> Result<i32, AppError> {
    value
        .with_scale_round(0, RoundingMode::HalfUp)
        .to_i32()
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("kuantitas terlalu besar")))
}

/// Bagi jumlah jadi ke tiap output sesuai porsi kuantitas rencana.
///
/// Pembagian memakai satuan stok bulat karena `products.stock_quantity` masih
/// `INT`. Sisa pembulatan masuk ke output terakhir, jadi jumlahnya selalu sama
/// dengan jumlah yang diminta.
fn allocate_produced(
    outputs: &[crate::domain::production_batch::ProductionBatchOutput],
    total: &BigDecimal,
) -> Result<Vec<BigDecimal>, AppError> {
    let total_units = i64::from(to_stock_units(total)?);
    if outputs.len() == 1 {
        return Ok(vec![BigDecimal::from(total_units)]);
    }

    let planned: Vec<i64> = outputs
        .iter()
        .map(|output| {
            output
                .planned_qty
                .with_scale_round(0, RoundingMode::HalfUp)
                .to_i64()
                .unwrap_or(0)
                .max(0)
        })
        .collect();
    let planned_sum: i64 = planned.iter().sum();
    if planned_sum <= 0 {
        return Err(AppError::validation("kuantitas rencana output tidak valid"));
    }

    let mut remaining = total_units;
    let mut result = Vec::with_capacity(outputs.len());
    for (index, qty) in planned.iter().enumerate() {
        if index + 1 == planned.len() {
            result.push(BigDecimal::from(remaining));
            break;
        }
        let share = ((qty * total_units) + planned_sum / 2) / planned_sum;
        let share = share.clamp(0, remaining);
        remaining -= share;
        result.push(BigDecimal::from(share));
    }
    Ok(result)
}
