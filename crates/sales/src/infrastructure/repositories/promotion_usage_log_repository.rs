use crate::domain::promotion_usage_log::PromotionUsageLog;
use crate::infrastructure::models::PromotionUsageLogRow;
use crate::ports::PromotionUsageLogRepository;
use shared::{error::AppError, uow::UnitOfWork};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxPromotionUsageLogRepository {
    pool: MySqlPool,
}

impl SqlxPromotionUsageLogRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    fn to_log(&self, row: PromotionUsageLogRow) -> Result<PromotionUsageLog, AppError> {
        let id = Uuid::parse_str(&row.id).map_err(|_| {
            AppError::Internal(anyhow::anyhow!("id log pemakaian promo tidak valid"))
        })?;
        let promotion_id = Uuid::parse_str(&row.promotion_id).map_err(|_| {
            AppError::Internal(anyhow::anyhow!(
                "promotion_id log pemakaian promo tidak valid"
            ))
        })?;
        let customer_id = row
            .customer_id
            .as_deref()
            .map(Uuid::parse_str)
            .transpose()
            .map_err(|_| {
                AppError::Internal(anyhow::anyhow!(
                    "customer_id log pemakaian promo tidak valid"
                ))
            })?;
        let product_id = row
            .product_id
            .as_deref()
            .map(Uuid::parse_str)
            .transpose()
            .map_err(|_| {
                AppError::Internal(anyhow::anyhow!(
                    "product_id log pemakaian promo tidak valid"
                ))
            })?;

        Ok(PromotionUsageLog {
            id,
            promotion_id,
            customer_id,
            product_id,
            usage_date: row.usage_date,
            qty_used: row.qty_used,
        })
    }
}

#[async_trait::async_trait]
impl PromotionUsageLogRepository for SqlxPromotionUsageLogRepository {
    async fn list_by_promotion(
        &self,
        promotion_id: Uuid,
    ) -> Result<Vec<PromotionUsageLog>, AppError> {
        let rows = sqlx::query_as::<_, PromotionUsageLogRow>(
            "SELECT id, promotion_id, customer_id, product_id, usage_date, qty_used \
             FROM promotion_usage_logs WHERE promotion_id = ?",
        )
        .bind(promotion_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(|row| self.to_log(row)).collect()
    }

    async fn create(
        &self,
        uow: &mut UnitOfWork<'_>,
        log: &PromotionUsageLog,
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO promotion_usage_logs (id, promotion_id, customer_id, product_id, usage_date, qty_used) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(log.id.to_string())
        .bind(log.promotion_id.to_string())
        .bind(log.customer_id.map(|id| id.to_string()))
        .bind(log.product_id.map(|id| id.to_string()))
        .bind(log.usage_date)
        .bind(&log.qty_used)
        .execute(uow.conn())
        .await
        .map_err(|err| {
            shared::error::map_foreign_key_violation(err, "promo, customer, atau produk tidak ditemukan")
        })?;
        Ok(())
    }

    async fn count_by_promotion_customer(
        &self,
        uow: &mut UnitOfWork<'_>,
        promotion_id: Uuid,
        customer_id: Uuid,
        since: Option<time::Date>,
    ) -> Result<i64, AppError> {
        let count: i64 = sqlx::query_scalar(
            "SELECT CAST(COUNT(*) AS SIGNED) FROM promotion_usage_logs \
             WHERE promotion_id = ? AND customer_id = ? \
             AND (? IS NULL OR usage_date >= ?)",
        )
        .bind(promotion_id.to_string())
        .bind(customer_id.to_string())
        .bind(since)
        .bind(since)
        .fetch_one(uow.conn())
        .await?;
        Ok(count)
    }
}
