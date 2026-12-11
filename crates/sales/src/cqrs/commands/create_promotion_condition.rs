use crate::{domain::promotion_condition::PromotionCondition, ports::PromotionConditionRepository};
use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

pub struct CreatePromotionConditionCommand {
    pub promotion_id: Uuid,
    pub condition_type: String,
    pub target_type: String,
    pub target_id: Option<Uuid>,
    pub required_value: BigDecimal,
}

pub struct CreatePromotionConditionHandler<'a> {
    repo: &'a dyn PromotionConditionRepository,
}

impl<'a> CreatePromotionConditionHandler<'a> {
    pub fn new(repo: &'a dyn PromotionConditionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: CreatePromotionConditionCommand,
    ) -> Result<PromotionCondition, AppError> {
        let condition_type =
            crate::domain::promotion_condition::ConditionType::parse(&cmd.condition_type)
                .map_err(|err| AppError::validation(err.to_string()))?;
        let target_type = crate::domain::promotion_condition::TargetType::parse(&cmd.target_type)
            .map_err(|err| AppError::validation(err.to_string()))?;

        let condition = PromotionCondition::new(
            cmd.promotion_id,
            condition_type,
            target_type,
            cmd.target_id,
            cmd.required_value,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.create(&condition).await?;
        Ok(condition)
    }
}
