//! Command untuk menonaktifkan supplier (`DELETE` pada API).

use shared::error::AppError;
use uuid::Uuid;

use crate::ports::supplier_repository::SupplierRepository;

/// Niat menonaktifkan supplier tanpa menghapus barisnya.
pub struct DeactivateSupplierCommand {
    pub id: Uuid,
}

/// Penanganan command nonaktifkan supplier.
pub struct DeactivateSupplierHandler<'a> {
    repo: &'a dyn SupplierRepository,
}

impl<'a> DeactivateSupplierHandler<'a> {
    pub fn new(repo: &'a dyn SupplierRepository) -> Self {
        Self { repo }
    }

    /// Mengembalikan `()`; repository yang memutuskan 404 bila ID tidak ada.
    pub async fn handle(&self, cmd: DeactivateSupplierCommand) -> Result<(), AppError> {
        self.repo.set_active(cmd.id, false).await
    }
}
