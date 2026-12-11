use crate::domain::promotion_condition::PromotionCondition;
use crate::ports::PromotionConditionRepository;
use shared::error::AppError;
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxPromotionConditionRepository {
    pool: MySqlPool,
}

impl SqlxPromotionConditionRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl PromotionConditionRepository for SqlxPromotionConditionRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PromotionCondition>, AppError> {
        let row = sqlx::query_as::<
            _,
            (
                String,
                String,
                String,
                String,
                Option<String>,
                bigdecimal::BigDecimal,
            ),
        >(
            "SELECT id, promotion_id, condition_type, target_type, target_id, required_value \
             FROM promotion_conditions WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        Ok(row
            .map(|r| -> Result<PromotionCondition, AppError> {
                let id = Uuid::parse_str(&r.0).map_err(|_| {
                    AppError::Internal(anyhow::anyhow!("id syarat promo tidak valid"))
                })?;
                let promotion_id = Uuid::parse_str(&r.1).map_err(|_| {
                    AppError::Internal(anyhow::anyhow!("promotion_id syarat promo tidak valid"))
                })?;
                let condition_type = crate::domain::promotion_condition::ConditionType::parse(&r.2)
                    .map_err(|_| {
                        AppError::Internal(anyhow::anyhow!("tipe syarat promo tidak dikenal"))
                    })?;
                let target_type = crate::domain::promotion_condition::TargetType::parse(&r.3)
                    .map_err(|_| {
                        AppError::Internal(anyhow::anyhow!(
                            "tipe target syarat promo tidak dikenal"
                        ))
                    })?;
                let target_id =
                    r.4.as_deref()
                        .map(|s| {
                            Uuid::parse_str(s).map_err(|_| {
                                AppError::Internal(anyhow::anyhow!(
                                    "target_id syarat promo tidak valid"
                                ))
                            })
                        })
                        .transpose()?;
                Ok(PromotionCondition {
                    id,
                    promotion_id,
                    condition_type,
                    target_type,
                    target_id,
                    required_value: r.5,
                })
            })
            .transpose()?)
    }

    async fn list_by_promotion(
        &self,
        promotion_id: Uuid,
    ) -> Result<Vec<PromotionCondition>, AppError> {
        let rows = sqlx::query_as::<
            _,
            (
                String,
                String,
                String,
                String,
                Option<String>,
                bigdecimal::BigDecimal,
            ),
        >(
            "SELECT id, promotion_id, condition_type, target_type, target_id, required_value \
             FROM promotion_conditions WHERE promotion_id = ?",
        )
        .bind(promotion_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| -> Result<PromotionCondition, AppError> {
                let id = Uuid::parse_str(&r.0).map_err(|_| {
                    AppError::Internal(anyhow::anyhow!("id syarat promo tidak valid"))
                })?;
                let promotion_id = Uuid::parse_str(&r.1).map_err(|_| {
                    AppError::Internal(anyhow::anyhow!("promotion_id syarat promo tidak valid"))
                })?;
                let condition_type = crate::domain::promotion_condition::ConditionType::parse(&r.2)
                    .map_err(|_| {
                        AppError::Internal(anyhow::anyhow!("tipe syarat promo tidak dikenal"))
                    })?;
                let target_type = crate::domain::promotion_condition::TargetType::parse(&r.3)
                    .map_err(|_| {
                        AppError::Internal(anyhow::anyhow!(
                            "tipe target syarat promo tidak dikenal"
                        ))
                    })?;
                let target_id =
                    r.4.as_deref()
                        .map(|s| {
                            Uuid::parse_str(s).map_err(|_| {
                                AppError::Internal(anyhow::anyhow!(
                                    "target_id syarat promo tidak valid"
                                ))
                            })
                        })
                        .transpose()?;
                Ok(PromotionCondition {
                    id,
                    promotion_id,
                    condition_type,
                    target_type,
                    target_id,
                    required_value: r.5,
                })
            })
            .collect::<Result<Vec<_>, _>>()?)
    }

    async fn create(&self, condition: &PromotionCondition) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO promotion_conditions (id, promotion_id, condition_type, target_type, target_id, required_value) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(condition.id.to_string())
        .bind(condition.promotion_id.to_string())
        .bind(condition.condition_type.as_str())
        .bind(condition.target_type.as_str())
        .bind(condition.target_id.map(|id| id.to_string()))
        .bind(&condition.required_value)
        .execute(&self.pool)
        .await
        .map_err(|err| shared::error::map_foreign_key_violation(err, "promo tidak ditemukan"))?;
        Ok(())
    }

    async fn update(&self, condition: &PromotionCondition) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE promotion_conditions SET condition_type = ?, target_type = ?, target_id = ?, required_value = ? \
             WHERE id = ?",
        )
        .bind(condition.condition_type.as_str())
        .bind(condition.target_type.as_str())
        .bind(condition.target_id.map(|id| id.to_string()))
        .bind(&condition.required_value)
        .bind(condition.id.to_string())
        .execute(&self.pool)
        .await?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("syarat promo tidak ditemukan"));
        }
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let result = sqlx::query("DELETE FROM promotion_conditions WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("syarat promo tidak ditemukan"));
        }
        Ok(())
    }
}
