use crate::domain::promotion_reward::PromotionReward;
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
}

#[async_trait::async_trait]
impl PromotionRewardRepository for SqlxPromotionRewardRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PromotionReward>, AppError> {
        let row = sqlx::query_as::<_, (String, String, String, String, Option<String>, bigdecimal::BigDecimal, Option<bigdecimal::BigDecimal>, Option<i32>)>(
            "SELECT id, promotion_id, reward_type, target_type, target_id, reward_value, max_discount_amount, limit_per_customer \
             FROM promotion_rewards WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| PromotionReward {
            id: Uuid::parse_str(&r.0).unwrap_or_default(),
            promotion_id: Uuid::parse_str(&r.1).unwrap_or_default(),
            reward_type: crate::domain::promotion_reward::RewardType::parse(&r.2)
                .unwrap_or(crate::domain::promotion_reward::RewardType::DiscountFixed),
            target_type: crate::domain::promotion_reward::RewardTargetType::parse(&r.3)
                .unwrap_or(crate::domain::promotion_reward::RewardTargetType::Product),
            target_id: r.4.as_deref().and_then(|s| Uuid::parse_str(s).ok()),
            reward_value: r.5,
            max_discount_amount: r.6,
            limit_per_customer: r.7,
        }))
    }

    async fn list_by_promotion(
        &self,
        promotion_id: Uuid,
    ) -> Result<Vec<PromotionReward>, AppError> {
        let rows = sqlx::query_as::<_, (String, String, String, String, Option<String>, bigdecimal::BigDecimal, Option<bigdecimal::BigDecimal>, Option<i32>)>(
            "SELECT id, promotion_id, reward_type, target_type, target_id, reward_value, max_discount_amount, limit_per_customer \
             FROM promotion_rewards WHERE promotion_id = ?",
        )
        .bind(promotion_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| PromotionReward {
                id: Uuid::parse_str(&r.0).unwrap_or_default(),
                promotion_id: Uuid::parse_str(&r.1).unwrap_or_default(),
                reward_type: crate::domain::promotion_reward::RewardType::parse(&r.2)
                    .unwrap_or(crate::domain::promotion_reward::RewardType::DiscountFixed),
                target_type: crate::domain::promotion_reward::RewardTargetType::parse(&r.3)
                    .unwrap_or(crate::domain::promotion_reward::RewardTargetType::Product),
                target_id: r.4.as_deref().and_then(|s| Uuid::parse_str(s).ok()),
                reward_value: r.5,
                max_discount_amount: r.6,
                limit_per_customer: r.7,
            })
            .collect())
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
        .await?;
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
