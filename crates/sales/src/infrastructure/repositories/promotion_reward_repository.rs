use crate::domain::promotion_reward::PromotionReward;
use crate::infrastructure::models::PromotionRewardRow;
use crate::ports::PromotionRewardRepository;
use shared::error::AppError;
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxPromotionRewardRepository {
    pool: MySqlPool,
}

impl SqlxPromotionRewardRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    fn to_reward(&self, row: PromotionRewardRow) -> Result<PromotionReward, AppError> {
        let id = Uuid::parse_str(&row.id)
            .map_err(|_| AppError::Internal(anyhow::anyhow!("id hadiah promo tidak valid")))?;
        let promotion_id = Uuid::parse_str(&row.promotion_id).map_err(|_| {
            AppError::Internal(anyhow::anyhow!("promotion_id hadiah promo tidak valid"))
        })?;
        let reward_type = crate::domain::promotion_reward::RewardType::parse(&row.reward_type)
            .map_err(|_| AppError::Internal(anyhow::anyhow!("tipe hadiah promo tidak dikenal")))?;
        let target_type =
            crate::domain::promotion_reward::RewardTargetType::parse(&row.target_type).map_err(
                |_| AppError::Internal(anyhow::anyhow!("tipe target hadiah promo tidak dikenal")),
            )?;
        let target_id = row
            .target_id
            .as_deref()
            .map(Uuid::parse_str)
            .transpose()
            .map_err(|_| {
                AppError::Internal(anyhow::anyhow!("target_id hadiah promo tidak valid"))
            })?;

        Ok(PromotionReward {
            id,
            promotion_id,
            reward_type,
            target_type,
            target_id,
            reward_value: row.reward_value,
            max_discount_amount: row.max_discount_amount,
            limit_per_customer: row.limit_per_customer,
        })
    }
}

#[async_trait::async_trait]
impl PromotionRewardRepository for SqlxPromotionRewardRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PromotionReward>, AppError> {
        let row = sqlx::query_as::<_, PromotionRewardRow>(
            "SELECT id, promotion_id, reward_type, target_type, target_id, reward_value, max_discount_amount, limit_per_customer \
             FROM promotion_rewards WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(row) => Ok(Some(self.to_reward(row)?)),
            None => Ok(None),
        }
    }

    async fn list_by_promotion(
        &self,
        promotion_id: Uuid,
    ) -> Result<Vec<PromotionReward>, AppError> {
        let rows = sqlx::query_as::<_, PromotionRewardRow>(
            "SELECT id, promotion_id, reward_type, target_type, target_id, reward_value, max_discount_amount, limit_per_customer \
             FROM promotion_rewards WHERE promotion_id = ? ORDER BY id ASC",
        )
        .bind(promotion_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(|row| self.to_reward(row)).collect()
    }

    async fn create(&self, reward: &PromotionReward) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO promotion_rewards (id, promotion_id, reward_type, target_type, target_id, reward_value, max_discount_amount, limit_per_customer) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(reward.id.to_string())
        .bind(reward.promotion_id.to_string())
        .bind(reward.reward_type.as_str())
        .bind(reward.target_type.as_str())
        .bind(reward.target_id.map(|id| id.to_string()))
        .bind(&reward.reward_value)
        .bind(&reward.max_discount_amount)
        .bind(reward.limit_per_customer)
        .execute(&self.pool)
        .await
        .map_err(|err| {
            shared::error::map_foreign_key_violation(err, "promo tidak ditemukan")
        })?;
        Ok(())
    }

    async fn update(&self, reward: &PromotionReward) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE promotion_rewards SET reward_type = ?, target_type = ?, target_id = ?, reward_value = ?, max_discount_amount = ?, limit_per_customer = ? \
             WHERE id = ?",
        )
        .bind(reward.reward_type.as_str())
        .bind(reward.target_type.as_str())
        .bind(reward.target_id.map(|id| id.to_string()))
        .bind(&reward.reward_value)
        .bind(&reward.max_discount_amount)
        .bind(reward.limit_per_customer)
        .bind(reward.id.to_string())
        .execute(&self.pool)
        .await?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("hadiah promo tidak ditemukan"));
        }
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let result = sqlx::query("DELETE FROM promotion_rewards WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("hadiah promo tidak ditemukan"));
        }
        Ok(())
    }
}
