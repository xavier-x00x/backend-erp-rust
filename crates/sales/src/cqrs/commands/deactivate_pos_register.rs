use crate::ports::pos_register_repository::PosRegisterRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct DeactivatePosRegisterCommand {
    pub id: Uuid,
}

pub struct DeactivatePosRegisterHandler<'a> {
    repo: &'a dyn PosRegisterRepository,
}

impl<'a> DeactivatePosRegisterHandler<'a> {
    pub fn new(repo: &'a dyn PosRegisterRepository) -> Self {
        Self { repo }
    }

    /// Menonaktifkan register; baris tidak dihapus.
    pub async fn handle(&self, cmd: DeactivatePosRegisterCommand) -> Result<(), AppError> {
        let mut register = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("register tidak ditemukan"))?;

        register.deactivate();
        self.repo.update(&register).await
    }
}
