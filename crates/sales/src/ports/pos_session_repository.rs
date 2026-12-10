use crate::domain::pos_session::PosSession;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait PosSessionRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PosSession>, AppError>;
    async fn find_open_by_register(
        &self,
        register_id: Uuid,
    ) -> Result<Option<PosSession>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<PosSession>, AppError>;
    async fn create(&self, session: &PosSession) -> Result<(), AppError>;
    async fn update(&self, session: &PosSession) -> Result<(), AppError>;
}
