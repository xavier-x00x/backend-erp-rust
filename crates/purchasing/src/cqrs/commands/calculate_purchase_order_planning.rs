use crate::{
    domain::purchase_order_planning::PurchaseOrderPlanning,
    ports::purchase_order_planning_repository::PurchaseOrderPlanningRepository,
};
use bigdecimal::{BigDecimal, RoundingMode};
use jiff::Timestamp;
use shared::{decimal_math::sqrt, error::AppError};
use sqlx::MySqlPool;
use std::collections::HashMap;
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

    /// Hitung ulang rekomendasi per toko. Stok tiap toko dihitung dari gudang
    /// milik toko itu saja, tidak digabung dengan toko lain.
    pub async fn handle(
        &self,
        cmd: CalculatePlanningCommand,
    ) -> Result<Vec<PurchaseOrderPlanning>, AppError> {
        let calculated_date = cmd.date.unwrap_or_else(Timestamp::now);
        let store_ids = self.target_stores(cmd.store_id).await?;
        let candidates = self.repo.candidates().await?;
        let mut created = Vec::new();

        for store_id in store_ids {
            let stock_by_product = self.stock_by_product(store_id).await?;
            for candidate in &candidates {
                let current_stock = stock_by_product
                    .get(&candidate.product_id)
                    .cloned()
                    .unwrap_or_else(|| BigDecimal::from(0));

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
                    Some(store_id),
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
        }

        Ok(created)
    }

    /// Total stok per produk dari gudang milik satu toko saja.
    async fn stock_by_product(
        &self,
        store_id: Uuid,
    ) -> Result<HashMap<Uuid, BigDecimal>, AppError> {
        let rows: Vec<(String, BigDecimal)> = sqlx::query_as(
            "SELECT s.product_id, COALESCE(SUM(s.quantity), 0) FROM inventory_stocks s \
             JOIN warehouses w ON w.id = s.warehouse_id \
             WHERE w.store_id = ? GROUP BY s.product_id",
        )
        .bind(store_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter()
            .map(|(product_id, quantity)| {
                let product_id = Uuid::parse_str(&product_id)
                    .map_err(|_| AppError::Internal(anyhow::anyhow!("id produk tidak valid")))?;
                Ok((product_id, quantity))
            })
            .collect()
    }

    /// Toko tujuan: satu toko dari command, atau semua toko aktif bila kosong.
    async fn target_stores(&self, store_id: Option<Uuid>) -> Result<Vec<Uuid>, AppError> {
        let rows: Vec<String> =
            match store_id {
                Some(id) => sqlx::query_scalar("SELECT id FROM stores WHERE id = ?")
                    .bind(id.to_string())
                    .fetch_optional(&self.pool)
                    .await?
                    .map(|row: String| vec![row])
                    .ok_or_else(|| AppError::validation("toko tidak ditemukan"))?,
                None => sqlx::query_scalar(
                    "SELECT id FROM stores WHERE is_active = TRUE ORDER BY created_at ASC, id ASC",
                )
                .fetch_all(&self.pool)
                .await?,
            };

        rows.iter()
            .map(|id| {
                Uuid::parse_str(id)
                    .map_err(|_| AppError::Internal(anyhow::anyhow!("id toko tidak valid")))
            })
            .collect()
    }
}
