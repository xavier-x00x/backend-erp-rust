use crate::ports::point_exclusion_repository::PointExclusionRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct DeletePointExclusionCommand {
    pub id: Uuid,
}

pub struct DeletePointExclusionHandler<'a> {
    repo: &'a dyn PointExclusionRepository,
}

impl<'a> DeletePointExclusionHandler<'a> {
    pub fn new(repo: &'a dyn PointExclusionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: DeletePointExclusionCommand) -> Result<(), AppError> {
        self.repo.set_active(cmd.id, false).await
    }
}
