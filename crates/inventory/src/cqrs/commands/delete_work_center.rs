use crate::ports::work_center_repository::WorkCenterRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct DeleteWorkCenterCommand {
    pub id: Uuid,
}
pub struct DeleteWorkCenterHandler<'a> {
    repo: &'a dyn WorkCenterRepository,
}
impl<'a> DeleteWorkCenterHandler<'a> {
    pub fn new(repo: &'a dyn WorkCenterRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, cmd: DeleteWorkCenterCommand) -> Result<(), AppError> {
        self.repo.delete(cmd.id).await
    }
}
