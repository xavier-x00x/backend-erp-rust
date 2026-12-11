use crate::{domain::promotion_condition::PromotionCondition, ports::PromotionConditionRepository};
use bigdecimal::{BigDecimal, Signed};
use shared::error::AppError;
use uuid::Uuid;

pub struct UpdatePromotionConditionCommand {
    pub id: Uuid,
    pub condition_type: String,
    pub target_type: String,
    pub target_id: Option<Uuid>,
    pub required_value: BigDecimal,
}

pub struct UpdatePromotionConditionHandler<'a> {
    repo: &'a dyn PromotionConditionRepository,
}

impl<'a> UpdatePromotionConditionHandler<'a> {
    pub fn new(repo: &'a dyn PromotionConditionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: UpdatePromotionConditionCommand,
    ) -> Result<PromotionCondition, AppError> {
        let mut condition = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("syarat promo tidak ditemukan"))?;

        let condition_type =
            crate::domain::promotion_condition::ConditionType::parse(&cmd.condition_type)
                .map_err(|err| AppError::validation(err.to_string()))?;
        let target_type = crate::domain::promotion_condition::TargetType::parse(&cmd.target_type)
            .map_err(|err| AppError::validation(err.to_string()))?;

        if cmd.required_value.is_negative() {
            return Err(AppError::validation(
                "nilai syarat promo tidak boleh negatif",
            ));
        }

        condition.condition_type = condition_type;
        condition.target_type = target_type;
        condition.target_id = cmd.target_id;
        condition.required_value = cmd.required_value;

        self.repo.update(&condition).await?;
        Ok(condition)
    }
}
