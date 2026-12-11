use crate::ports::PromotionRewardRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct DeletePromotionRewardCommand {
    pub id: Uuid,
}

pub struct DeletePromotionRewardHandler<'a> {
    repo: &'a dyn PromotionRewardRepository,
}

impl<'a> DeletePromotionRewardHandler<'a> {
    pub fn new(repo: &'a dyn PromotionRewardRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: DeletePromotionRewardCommand) -> Result<(), AppError> {
        self.repo.delete(cmd.id).await
    }
}
