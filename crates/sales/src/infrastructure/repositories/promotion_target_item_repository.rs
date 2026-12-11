use crate::domain::promotion_target_item::PromotionTargetItem;
use crate::ports::PromotionTargetItemRepository;
use shared::error::AppError;
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxPromotionTargetItemRepository {
    pool: MySqlPool,
}

impl SqlxPromotionTargetItemRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl PromotionTargetItemRepository for SqlxPromotionTargetItemRepository {
    async fn list_by_promotion(
        &self,
        promotion_id: Uuid,
    ) -> Result<Vec<PromotionTargetItem>, AppError> {
        let rows = sqlx::query_as::<_, (String, String, String, bool)>(
            "SELECT id, promotion_id, product_id, is_condition FROM promotion_target_items WHERE promotion_id = ?",
        )
        .bind(promotion_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| -> Result<PromotionTargetItem, AppError> {
                let id = Uuid::parse_str(&r.0).map_err(|_| {
                    AppError::Internal(anyhow::anyhow!("id item target promo tidak valid"))
                })?;
                let promotion_id = Uuid::parse_str(&r.1).map_err(|_| {
                    AppError::Internal(anyhow::anyhow!(
                        "promotion_id item target promo tidak valid"
                    ))
                })?;
                let product_id = Uuid::parse_str(&r.2).map_err(|_| {
                    AppError::Internal(anyhow::anyhow!("product_id item target promo tidak valid"))
                })?;
                Ok(PromotionTargetItem {
                    id,
                    promotion_id,
                    product_id,
                    is_condition: r.3,
                })
            })
            .collect::<Result<Vec<_>, _>>()?)
    }

    async fn create(&self, item: &PromotionTargetItem) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO promotion_target_items (id, promotion_id, product_id, is_condition) VALUES (?, ?, ?, ?)",
        )
        .bind(item.id.to_string())
        .bind(item.promotion_id.to_string())
        .bind(item.product_id.to_string())
        .bind(item.is_condition)
        .execute(&self.pool)
        .await
        .map_err(|err| shared::error::map_foreign_key_violation(err, "promo atau produk tidak ditemukan"))?;
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let result = sqlx::query("DELETE FROM promotion_target_items WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("item target promo tidak ditemukan"));
        }
        Ok(())
    }
}
