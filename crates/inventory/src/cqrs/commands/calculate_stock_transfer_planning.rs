use crate::{
    domain::stock_transfer_planning::StockTransferPlanning,
    ports::stock_transfer_planning_repository::StockTransferPlanningRepository,
};
use bigdecimal::BigDecimal;
use shared::error::AppError;
use std::str::FromStr;
use uuid::Uuid;

pub struct CalculateStockTransferPlanningCommand {
    pub store_id: Uuid,
    pub date: Option<String>,
    pub force_recal: bool,
}

pub struct CalculateStockTransferPlanningHandler<'a> {
    repo: &'a dyn StockTransferPlanningRepository,
}

impl<'a> CalculateStockTransferPlanningHandler<'a> {
    pub fn new(repo: &'a dyn StockTransferPlanningRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: CalculateStockTransferPlanningCommand) -> Result<(), AppError> {
        let mut calc_date = jiff::Timestamp::now();
        if let Some(d) = &cmd.date
            && let Ok(parsed) = d.parse::<jiff::civil::Date>()
            && let Ok(zdt) = parsed.to_zoned_datetime(jiff::tz::TimeZone::UTC)
        {
            calc_date = zdt.timestamp();
        }
        let date_str = calc_date.to_string()[..10].to_string();
        if cmd.force_recal {
            let _ = self.repo.delete_by_date(cmd.store_id, &date_str).await;
        }

        let data = self.repo.find_planning_data(cmd.store_id).await?;
        let z_score: f64 = 1.65;
        let default_lead_time = 2;
        let mut plans = Vec::new();

        for pd in data {
            let avg_daily = to_f64(&pd.average_daily_sales);
            let avg_daily = if avg_daily <= 0.0 { 1.0 } else { avg_daily };
            let current_stock = to_f64(&pd.current_stock);
            let max_stock = to_f64(&pd.max_stock_qty);
            let dc_available = to_f64(&pd.dc_available_stock);
            let mut lead_time = pd.default_lead_time_days;
            if lead_time <= 0 {
                lead_time = default_lead_time;
            }
            let lead_time_demand = avg_daily * f64::from(lead_time);

            let std_dev = avg_daily * 0.2;
            let dynamic_safety = z_score * (f64::from(lead_time)).sqrt() * std_dev;
            let static_safety = to_f64(&pd.safety_stock_qty);
            let effective_safety = static_safety.max(dynamic_safety);

            let reorder_point = lead_time_demand + effective_safety;

            if current_stock > reorder_point {
                continue;
            }

            let mut recommended = max_stock - current_stock;
            if recommended <= 0.0 {
                recommended = reorder_point - current_stock;
            }
            if recommended <= 0.0 {
                recommended = avg_daily;
            }

            let rec_dec = recommended;
            let dc_deficit = if dc_available < rec_dec {
                rec_dec - dc_available
            } else {
                0.0
            };

            let plan = StockTransferPlanning::new(
                pd.store_id,
                pd.destination_warehouse_id,
                pd.source_warehouse_id,
                pd.product_id,
                pd.product_name,
                pd.uom_id,
                pd.uom_code,
                pd.current_stock.clone(),
                BigDecimal::from_str(&static_safety.to_string()).unwrap_or_default(),
                BigDecimal::from_str(&dynamic_safety.to_string()).unwrap_or_default(),
                pd.max_stock_qty.clone(),
                BigDecimal::from_str(&reorder_point.to_string()).unwrap_or_default(),
                pd.average_daily_sales.clone(),
                lead_time,
                BigDecimal::from_str(&lead_time_demand.to_string()).unwrap_or_default(),
                pd.dc_available_stock.clone(),
                BigDecimal::from_str(&dc_deficit.to_string()).unwrap_or_default(),
                pd.has_bom,
                BigDecimal::from_str(&recommended.to_string()).unwrap_or_default(),
                calc_date,
            )
            .map_err(|e| AppError::validation(e.to_string()))?;
            plans.push(plan);
        }

        if !plans.is_empty() {
            self.repo.save_batch(&plans).await?;
        }
        Ok(())
    }
}

fn to_f64(v: &BigDecimal) -> f64 {
    use bigdecimal::ToPrimitive;
    v.to_f64().unwrap_or(0.0)
}
