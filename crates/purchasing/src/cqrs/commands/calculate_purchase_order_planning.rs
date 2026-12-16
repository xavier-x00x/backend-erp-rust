use crate::{
    domain::purchase_order_planning::PurchaseOrderPlanning,
    ports::purchase_order_planning_repository::PurchaseOrderPlanningRepository,
};
use bigdecimal::{BigDecimal, RoundingMode};
use jiff::Timestamp;
use shared::{decimal_math::sqrt, error::AppError};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct CalculatePlanningCommand {
    pub store_id: Option<Uuid>,
    pub date: Option<Timestamp>,
}

pub struct CalculatePlanningHandler<'a> {
    repo: &'a dyn PurchaseOrderPlanningRepository,
    pool: MySqlPool,
}

impl<'a> CalculatePlanningHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseOrderPlanningRepository, pool: MySqlPool) -> Self {
        Self { repo, pool }
    }

    /// Hitung ulang rekomendasi. Hasil dikembalikan, bukan dibaca dari tabel.
    pub async fn handle(
        &self,
        cmd: CalculatePlanningCommand,
    ) -> Result<Vec<PurchaseOrderPlanning>, AppError> {
        let calculated_date = cmd.date.unwrap_or_else(Timestamp::now);
        let mut created = Vec::new();

        for candidate in self.repo.candidates().await? {
            let current_stock: BigDecimal = sqlx::query_scalar(
                "SELECT COALESCE(SUM(quantity), 0) FROM inventory_stocks WHERE product_id = ?",
            )
            .bind(candidate.product_id.to_string())
            .fetch_one(&self.pool)
            .await?;

            let average_sales = if candidate.average_daily_sales <= 0 {
                BigDecimal::from(1)
            } else {
                candidate.average_daily_sales.clone()
            };

            let mut lead_time = candidate.lead_time_days;
            if lead_time <= 0 {
                lead_time = 7;
            }
            let lead_time_dec = BigDecimal::from(lead_time);

            let lead_time_demand =
                (&average_sales * &lead_time_dec).with_scale_round(3, RoundingMode::HalfUp);
            // Tingkat layanan 95%: z = 1.65; varians permintaan = lead time * rata-rata * 0.5.
            let z_score = BigDecimal::new(165.into(), 2);
            let variance = &lead_time_dec * &average_sales * BigDecimal::new(5.into(), 1);
            let mut dynamic_safety =
                (&z_score * sqrt(&variance)).with_scale_round(3, RoundingMode::HalfUp);
            if dynamic_safety < 1 {
                dynamic_safety = average_sales.clone();
            }

            let safety_stock = if candidate.safety_stock_quantity <= 0 {
                dynamic_safety.clone()
            } else {
                candidate.safety_stock_quantity.clone()
            };

            let reorder_point =
                (&lead_time_demand + &dynamic_safety).with_scale_round(3, RoundingMode::HalfUp);
            if current_stock > reorder_point {
                continue;
            }

            let mut target = (&lead_time_demand * BigDecimal::from(2) + &safety_stock)
                .with_scale_round(3, RoundingMode::HalfUp);
            if candidate.max_stock_quantity > 0 && candidate.max_stock_quantity < target {
                target = candidate.max_stock_quantity.clone();
            }
            let difference = &target - &current_stock;
            let recommended = if difference > 0 {
                difference.with_scale_round(3, RoundingMode::HalfUp)
            } else {
                BigDecimal::from(0)
            };

            let planning = PurchaseOrderPlanning::new(
                cmd.store_id,
                candidate.product_id,
                candidate.product_supplier_id,
                candidate.supplier_id,
                current_stock,
                safety_stock.with_scale_round(3, RoundingMode::HalfUp),
                reorder_point,
                candidate.average_daily_sales.clone(),
                lead_time,
                recommended,
                calculated_date,
            )
            .map_err(|err| AppError::validation(err.to_string()))?;

            self.repo.create(&planning).await?;
            created.push(planning);
        }

        Ok(created)
    }
}
