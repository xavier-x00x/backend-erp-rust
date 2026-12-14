use crate::{
    domain::point_exclusion::PointExclusion,
    ports::point_exclusion_repository::PointExclusionRepository,
};
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

pub struct CreatePointExclusionCommand {
    pub store_id: Option<Uuid>,
    pub store_name: Option<String>,
    pub target_type: String,
    pub target_id: Uuid,
    pub target_name: Option<String>,
    pub reason: Option<String>,
}

pub struct CreatePointExclusionHandler<'a> {
    repo: &'a dyn PointExclusionRepository,
}

impl<'a> CreatePointExclusionHandler<'a> {
    pub fn new(repo: &'a dyn PointExclusionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: CreatePointExclusionCommand,
    ) -> Result<PointExclusion, AppError> {
        let pe = PointExclusion::new(
            cmd.store_id,
            cmd.store_name,
            cmd.target_type,
            cmd.target_id,
            cmd.target_name,
            cmd.reason,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.create(uow, &pe).await?;
        Ok(pe)
    }
}
