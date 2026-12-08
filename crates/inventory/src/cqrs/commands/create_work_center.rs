use crate::domain::work_center::WorkCenter;
use crate::ports::work_center_repository::WorkCenterRepository;
use shared::error::AppError;

pub struct CreateWorkCenterCommand {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
}
pub struct CreateWorkCenterHandler<'a> {
    repo: &'a dyn WorkCenterRepository,
}
impl<'a> CreateWorkCenterHandler<'a> {
    pub fn new(repo: &'a dyn WorkCenterRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, cmd: CreateWorkCenterCommand) -> Result<WorkCenter, AppError> {
        let item = WorkCenter::new(cmd.code, cmd.name, cmd.description)
            .map_err(|e| AppError::validation(e.to_string()))?;
        self.repo.create(&item).await?;
        Ok(item)
    }
}
