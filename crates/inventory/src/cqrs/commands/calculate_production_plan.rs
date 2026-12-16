use crate::{
    domain::production_plan::ProductionPlan,
    ports::production_plan_repository::ProductionPlanRepository,
};
use bigdecimal::{BigDecimal, RoundingMode};
use shared::{decimal_math::sqrt, error::AppError};
use uuid::Uuid;

pub struct CalculateProductionPlanCommand {
    pub warehouse_id: Uuid,
    pub date: Option<String>,
    pub force_recal: bool,
}

pub struct CalculateProductionPlanHandler<'a> {
    repo: &'a dyn ProductionPlanRepository,
}

impl<'a> CalculateProductionPlanHandler<'a> {
    pub fn new(repo: &'a dyn ProductionPlanRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: CalculateProductionPlanCommand) -> Result<(), AppError> {
        let mut calc_date = jiff::Timestamp::now();
        if let Some(d) = &cmd.date
            && let Ok(parsed) = d.parse::<jiff::civil::Date>()
            && let Ok(zdt) = parsed.to_zoned_datetime(jiff::tz::TimeZone::UTC)
        {
            calc_date = zdt.timestamp();
        }
        let date_str = calc_date.to_string()[..10].to_string();
        if cmd.force_recal {
            self.repo
                .delete_by_date(cmd.warehouse_id, &date_str)
                .await?;
        }

        let data = self.repo.find_planning_data(cmd.warehouse_id).await?;
        // Tingkat layanan 95%: z = 1.65.
        let z_score = BigDecimal::new(165.into(), 2);
        let default_lead_time = 1;
        let mut plans = Vec::new();

        for pd in data {
            let avg_daily = if pd.average_daily_sales <= 0 {
                BigDecimal::from(1)
            } else {
                pd.average_daily_sales.clone()
            };
            let current_stock = pd.current_stock.clone();
            let max_stock = pd.max_stock_qty.clone();
            let mut lead_time = pd.default_lead_time_days;
            if lead_time <= 0 {
                lead_time = default_lead_time;
            }
            let lead_time_dec = BigDecimal::from(lead_time);
            let lead_time_demand = &avg_daily * &lead_time_dec;
            let effective_demand = &lead_time_demand + &pd.pending_transfer_demand;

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
                (&effective_demand + &effective_safety).with_scale_round(3, RoundingMode::HalfUp);

            if current_stock <= reorder_point {
                let mut recommended = &max_stock - &current_stock;
                let deficit = &reorder_point - &current_stock;
                if recommended < deficit {
                    recommended = deficit;
                }
                if recommended <= 0 {
                    recommended = avg_daily.clone();
                }
                let recommended = recommended.with_scale_round(3, RoundingMode::HalfUp);

                let plan = ProductionPlan::new(
                    pd.warehouse_id,
                    pd.work_center_id,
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
                    recommended,
                    calc_date,
                )
                .map_err(|e| AppError::validation(e.to_string()))?;
                plans.push(plan);
            }
        }

        if !plans.is_empty() {
            self.repo.save_batch(&plans).await?;
        }
        Ok(())
    }
}
