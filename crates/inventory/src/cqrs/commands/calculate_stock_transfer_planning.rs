use crate::{
    domain::stock_transfer_planning::StockTransferPlanning,
    ports::stock_transfer_planning_repository::StockTransferPlanningRepository,
};
use bigdecimal::{BigDecimal, RoundingMode};
use shared::{decimal_math::sqrt, error::AppError};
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
            self.repo.delete_by_date(cmd.store_id, &date_str).await?;
        }

        let data = self.repo.find_planning_data(cmd.store_id).await?;
        // Tingkat layanan 95%: z = 1.65.
        let z_score = BigDecimal::new(165.into(), 2);
        let default_lead_time = 2;
        let mut plans = Vec::new();

        for pd in data {
            let avg_daily = if pd.average_daily_sales <= 0 {
                BigDecimal::from(1)
            } else {
                pd.average_daily_sales.clone()
            };
            let current_stock = pd.current_stock.clone();
            let max_stock = pd.max_stock_qty.clone();
            let dc_available = pd.dc_available_stock.clone();
            let mut lead_time = pd.default_lead_time_days;
            if lead_time <= 0 {
                lead_time = default_lead_time;
            }
            let lead_time_dec = BigDecimal::from(lead_time);
            let lead_time_demand = &avg_daily * &lead_time_dec;

            // Simpangan baku = 20% rata-rata penjualan harian.
            let std_dev = &avg_daily * BigDecimal::new(2.into(), 1);
            let dynamic_safety = (&z_score * sqrt(&lead_time_dec) * std_dev)
                .with_scale_round(3, RoundingMode::HalfUp);
            let static_safety = pd.safety_stock_qty.clone();
            let effective_safety = if dynamic_safety > static_safety {
                dynamic_safety.clone()
            } else {
                static_safety.clone()
            };

            let reorder_point =
                (&lead_time_demand + &effective_safety).with_scale_round(3, RoundingMode::HalfUp);

            if current_stock > reorder_point {
                continue;
            }

            let mut recommended = &max_stock - &current_stock;
            if recommended <= 0 {
                recommended = &reorder_point - &current_stock;
            }
            if recommended <= 0 {
                recommended = avg_daily.clone();
            }
            let recommended = recommended.with_scale_round(3, RoundingMode::HalfUp);

            let dc_deficit = if dc_available < recommended {
                (&recommended - &dc_available).with_scale_round(3, RoundingMode::HalfUp)
            } else {
                BigDecimal::from(0)
            };

            let plan = StockTransferPlanning::new(
                pd.store_id,
                pd.destination_warehouse_id,
                pd.source_warehouse_id,
                pd.product_id,
                pd.product_name,
                pd.uom_id,
                pd.uom_code,
                current_stock,
                static_safety,
                dynamic_safety,
                max_stock,
                reorder_point,
                pd.average_daily_sales.clone(),
                lead_time,
                lead_time_demand.with_scale_round(3, RoundingMode::HalfUp),
                pd.dc_available_stock.clone(),
                dc_deficit,
                pd.has_bom,
                recommended,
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
