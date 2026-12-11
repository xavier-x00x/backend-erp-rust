use crate::ports::PromotionConditionRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct DeletePromotionConditionCommand {
    pub id: Uuid,
}

pub struct DeletePromotionConditionHandler<'a> {
    repo: &'a dyn PromotionConditionRepository,
}

impl<'a> DeletePromotionConditionHandler<'a> {
    pub fn new(repo: &'a dyn PromotionConditionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: DeletePromotionConditionCommand) -> Result<(), AppError> {
        self.repo.delete(cmd.id).await
    }
}
