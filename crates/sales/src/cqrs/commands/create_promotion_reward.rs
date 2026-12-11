use crate::{domain::promotion_reward::PromotionReward, ports::PromotionRewardRepository};
use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

pub struct CreatePromotionRewardCommand {
    pub promotion_id: Uuid,
    pub reward_type: String,
    pub target_type: String,
    pub target_id: Option<Uuid>,
    pub reward_value: BigDecimal,
    pub max_discount_amount: Option<BigDecimal>,
    pub limit_per_customer: Option<i32>,
}

pub struct CreatePromotionRewardHandler<'a> {
    repo: &'a dyn PromotionRewardRepository,
}

impl<'a> CreatePromotionRewardHandler<'a> {
    pub fn new(repo: &'a dyn PromotionRewardRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: CreatePromotionRewardCommand,
    ) -> Result<PromotionReward, AppError> {
        let reward_type = crate::domain::promotion_reward::RewardType::parse(&cmd.reward_type)
            .map_err(|err| AppError::validation(err.to_string()))?;
        let target_type =
            crate::domain::promotion_reward::RewardTargetType::parse(&cmd.target_type)
                .map_err(|err| AppError::validation(err.to_string()))?;

        let reward = PromotionReward::new(
            cmd.promotion_id,
            reward_type,
            target_type,
            cmd.target_id,
            cmd.reward_value,
            cmd.max_discount_amount,
            cmd.limit_per_customer,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.create(&reward).await?;
        Ok(reward)
    }
}
