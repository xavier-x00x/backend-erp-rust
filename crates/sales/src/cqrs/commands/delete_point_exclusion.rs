use crate::ports::point_exclusion_repository::PointExclusionRepository;
use shared::{error::AppError, uow::UnitOfWork};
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

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: DeletePointExclusionCommand,
    ) -> Result<(), AppError> {
        self.repo.set_active(uow, cmd.id, false).await
    }
}
