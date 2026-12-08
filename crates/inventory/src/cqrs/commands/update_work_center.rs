use crate::domain::work_center::WorkCenter;
use crate::ports::work_center_repository::WorkCenterRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct UpdateWorkCenterCommand {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
}
pub struct UpdateWorkCenterHandler<'a> {
    repo: &'a dyn WorkCenterRepository,
}
impl<'a> UpdateWorkCenterHandler<'a> {
    pub fn new(repo: &'a dyn WorkCenterRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, cmd: UpdateWorkCenterCommand) -> Result<WorkCenter, AppError> {
        let mut item = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("work center tidak ditemukan"))?;
        item.update(cmd.code, cmd.name, cmd.description, cmd.is_active)
            .map_err(|e| AppError::validation(e.to_string()))?;
        self.repo.update(&item).await?;
        Ok(item)
    }
}
