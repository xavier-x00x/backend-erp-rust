use crate::domain::promotion_usage_log::PromotionUsageLog;
use crate::ports::PromotionUsageLogRepository;
use shared::error::AppError;
use sqlx::MySqlPool;
use time::Date;
use uuid::Uuid;

pub struct SqlxPromotionUsageLogRepository {
    pool: MySqlPool,
}

impl SqlxPromotionUsageLogRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl PromotionUsageLogRepository for SqlxPromotionUsageLogRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PromotionUsageLog>, AppError> {
        let row = sqlx::query_as::<_, (String, String, Option<String>, Option<String>, Date, i32)>(
            "SELECT id, promotion_id, customer_id, product_id, usage_date, qty_used \
             FROM promotion_usage_logs WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| PromotionUsageLog {
            id: Uuid::parse_str(&r.0).unwrap_or_default(),
            promotion_id: Uuid::parse_str(&r.1).unwrap_or_default(),
            customer_id: r.2.as_deref().and_then(|s| Uuid::parse_str(s).ok()),
            product_id: r.3.as_deref().and_then(|s| Uuid::parse_str(s).ok()),
            usage_date: r.4,
            qty_used: r.5,
        }))
    }

    async fn list_by_promotion(
        &self,
        promotion_id: Uuid,
    ) -> Result<Vec<PromotionUsageLog>, AppError> {
        let rows =
            sqlx::query_as::<_, (String, String, Option<String>, Option<String>, Date, i32)>(
                "SELECT id, promotion_id, customer_id, product_id, usage_date, qty_used \
             FROM promotion_usage_logs WHERE promotion_id = ?",
            )
            .bind(promotion_id.to_string())
            .fetch_all(&self.pool)
            .await?;

        Ok(rows
            .into_iter()
            .map(|r| PromotionUsageLog {
                id: Uuid::parse_str(&r.0).unwrap_or_default(),
                promotion_id: Uuid::parse_str(&r.1).unwrap_or_default(),
                customer_id: r.2.as_deref().and_then(|s| Uuid::parse_str(s).ok()),
                product_id: r.3.as_deref().and_then(|s| Uuid::parse_str(s).ok()),
                usage_date: r.4,
                qty_used: r.5,
            })
            .collect())
    }

    async fn create(&self, log: &PromotionUsageLog) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO promotion_usage_logs (id, promotion_id, customer_id, product_id, usage_date, qty_used) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(log.id.to_string())
        .bind(log.promotion_id.to_string())
        .bind(log.customer_id.map(|id| id.to_string()))
        .bind(log.product_id.map(|id| id.to_string()))
        .bind(log.usage_date)
        .bind(log.qty_used)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let result = sqlx::query("DELETE FROM promotion_usage_logs WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("log pemakaian promo tidak ditemukan"));
        }
        Ok(())
    }
}
