use crate::ports::PromotionRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct DeactivatePromotionCommand {
    pub id: Uuid,
}

pub struct DeactivatePromotionHandler<'a> {
    repo: &'a dyn PromotionRepository,
}

impl<'a> DeactivatePromotionHandler<'a> {
    pub fn new(repo: &'a dyn PromotionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: DeactivatePromotionCommand) -> Result<(), AppError> {
        self.repo.set_active(cmd.id, false).await
    }
}
