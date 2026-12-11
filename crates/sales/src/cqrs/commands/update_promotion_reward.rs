use crate::{domain::promotion_reward::PromotionReward, ports::PromotionRewardRepository};
use bigdecimal::{BigDecimal, Signed};
use shared::error::AppError;
use uuid::Uuid;

pub struct UpdatePromotionRewardCommand {
    pub id: Uuid,
    pub reward_type: String,
    pub target_type: String,
    pub target_id: Option<Uuid>,
    pub reward_value: BigDecimal,
    pub max_discount_amount: Option<BigDecimal>,
    pub limit_per_customer: Option<i32>,
}

pub struct UpdatePromotionRewardHandler<'a> {
    repo: &'a dyn PromotionRewardRepository,
}

impl<'a> UpdatePromotionRewardHandler<'a> {
    pub fn new(repo: &'a dyn PromotionRewardRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: UpdatePromotionRewardCommand,
    ) -> Result<PromotionReward, AppError> {
        let mut reward = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("hadiah promo tidak ditemukan"))?;

        let reward_type = crate::domain::promotion_reward::RewardType::parse(&cmd.reward_type)
            .map_err(|err| AppError::validation(err.to_string()))?;
        let target_type =
            crate::domain::promotion_reward::RewardTargetType::parse(&cmd.target_type)
                .map_err(|err| AppError::validation(err.to_string()))?;

        if cmd.reward_value.is_negative() {
            return Err(AppError::validation(
                "nilai hadiah promo tidak boleh negatif",
            ));
        }
        if let Some(value) = &cmd.max_discount_amount
            && value.is_negative()
        {
            return Err(AppError::validation(
                "batas diskon maksimum tidak boleh negatif",
            ));
        }
        if let Some(limit) = cmd.limit_per_customer
            && limit < 0
        {
            return Err(AppError::validation(
                "batas per pelanggan tidak boleh negatif",
            ));
        }

        reward.reward_type = reward_type;
        reward.target_type = target_type;
        reward.target_id = cmd.target_id;
        reward.reward_value = cmd.reward_value;
        reward.max_discount_amount = cmd.max_discount_amount;
        reward.limit_per_customer = cmd.limit_per_customer;

        self.repo.update(&reward).await?;
        Ok(reward)
    }
}
