//! Command untuk menonaktifkan hubungan produk-supplier (`DELETE` pada API).

use shared::error::AppError;
use uuid::Uuid;

use crate::ports::product_supplier_repository::ProductSupplierRepository;

/// Niat menonaktifkan hubungan produk-supplier tanpa menghapus barisnya.
pub struct DeactivateProductSupplierCommand {
    pub id: Uuid,
}

/// Penanganan command nonaktifkan hubungan produk-supplier.
pub struct DeactivateProductSupplierHandler<'a> {
    repo: &'a dyn ProductSupplierRepository,
}

impl<'a> DeactivateProductSupplierHandler<'a> {
    pub fn new(repo: &'a dyn ProductSupplierRepository) -> Self {
        Self { repo }
    }

    /// Mengembalikan `()`; repository yang memutuskan 404 bila ID tidak ada.
    pub async fn handle(&self, cmd: DeactivateProductSupplierCommand) -> Result<(), AppError> {
        self.repo.set_active(cmd.id, false).await
    }
}
