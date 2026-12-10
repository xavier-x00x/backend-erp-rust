use crate::domain::pos_register::PosRegister;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait PosRegisterRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PosRegister>, AppError>;
    async fn find_by_code(&self, code: &str) -> Result<Option<PosRegister>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<PosRegister>, AppError>;
    async fn create(&self, register: &PosRegister) -> Result<(), AppError>;
    async fn update(&self, register: &PosRegister) -> Result<(), AppError>;
}
