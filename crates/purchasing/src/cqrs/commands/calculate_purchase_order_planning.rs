use crate::{
    domain::purchase_order_planning::PurchaseOrderPlanning,
    ports::purchase_order_planning_repository::PurchaseOrderPlanningRepository,
};
use bigdecimal::BigDecimal;
use inventory::{
    infrastructure::repositories::stock_repository::SqlxStockRepository,
    ports::stock_repository::StockRepository,
};
use jiff::Timestamp;
use shared::error::AppError;
use sqlx::MySqlPool;
use uuid::Uuid;

/// Tingkat layanan 95%.
const Z_SCORE: f64 = 1.65;

pub struct CalculatePlanningCommand {
    pub store_id: Option<Uuid>,
    pub date: Option<Timestamp>,
}

pub struct CalculatePlanningHandler<'a> {
    repo: &'a dyn PurchaseOrderPlanningRepository,
    stock: SqlxStockRepository,
}

impl<'a> CalculatePlanningHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseOrderPlanningRepository, pool: MySqlPool) -> Self {
        Self {
            repo,
            stock: SqlxStockRepository::with_pool(pool),
        }
    }

    /// Hitung ulang rekomendasi. Hasil dikembalikan, bukan dibaca dari tabel.
    pub async fn handle(
        &self,
        cmd: CalculatePlanningCommand,
    ) -> Result<Vec<PurchaseOrderPlanning>, AppError> {
        let calculated_date = cmd.date.unwrap_or_else(Timestamp::now);
        let mut created = Vec::new();

        for candidate in self.repo.candidates().await? {
            let current_stock = self.stock.stock_quantity(candidate.product_id).await?;

            let mut average_sales = to_f64(&candidate.average_daily_sales);
            if average_sales <= 0.0 {
                average_sales = 1.0;
            }

            let mut lead_time = candidate.lead_time_days;
            if lead_time <= 0 {
                lead_time = 7;
            }

            let lead_time_demand = average_sales * f64::from(lead_time);
            let mut dynamic_safety = Z_SCORE * (f64::from(lead_time) * average_sales * 0.5).sqrt();
            if dynamic_safety < 1.0 {
                dynamic_safety = average_sales;
            }

            let mut safety_stock = f64::from(candidate.safety_stock_quantity);
            if safety_stock <= 0.0 {
                safety_stock = dynamic_safety;
            }

            let reorder_point = lead_time_demand + dynamic_safety;
            if f64::from(current_stock) > reorder_point {
                continue;
            }

            let mut target = lead_time_demand * 2.0 + safety_stock;
            if candidate.max_stock_quantity > 0 && f64::from(candidate.max_stock_quantity) < target
            {
                target = f64::from(candidate.max_stock_quantity);
            }
            let recommended = (target - f64::from(current_stock)).max(0.0).round() as i32;

            let planning = PurchaseOrderPlanning::new(
                cmd.store_id,
                candidate.product_id,
                candidate.product_supplier_id,
                candidate.supplier_id,
                current_stock,
                safety_stock.round() as i32,
                reorder_point.round() as i32,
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

fn to_f64(value: &BigDecimal) -> f64 {
    use bigdecimal::ToPrimitive;
    value.to_f64().unwrap_or(0.0)
}
