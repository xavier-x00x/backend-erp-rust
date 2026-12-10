//! Command untuk memperbarui supplier.

use shared::error::AppError;
use uuid::Uuid;

use crate::{domain::supplier::Supplier, ports::supplier_repository::SupplierRepository};

/// Niat memperbarui supplier.
///
/// Field `None` berarti "pakai nilai lama". Pada field teks opsional,
/// `Some(None)` berarti "kosongkan".
pub struct UpdateSupplierCommand {
    pub id: Uuid,
    pub code: Option<String>,
    pub name: Option<String>,
    pub contact_person: Option<Option<String>>,
    pub email: Option<Option<String>>,
    pub phone: Option<Option<String>>,
    pub address: Option<Option<String>>,
    pub is_active: Option<bool>,
}

/// Penanganan command ubah supplier.
pub struct UpdateSupplierHandler<'a> {
    repo: &'a dyn SupplierRepository,
}

impl<'a> UpdateSupplierHandler<'a> {
    pub fn new(repo: &'a dyn SupplierRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: UpdateSupplierCommand) -> Result<Supplier, AppError> {
        let mut supplier = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("supplier tidak ditemukan"))?;

        let code = cmd.code.unwrap_or_else(|| supplier.code.clone());
        let name = cmd.name.unwrap_or_else(|| supplier.name.clone());
        let contact_person = cmd
            .contact_person
            .unwrap_or_else(|| supplier.contact_person.clone());
        let email = cmd.email.unwrap_or_else(|| supplier.email.clone());
        let phone = cmd.phone.unwrap_or_else(|| supplier.phone.clone());
        let address = cmd.address.unwrap_or_else(|| supplier.address.clone());
        let is_active = cmd.is_active.unwrap_or(supplier.is_active);

        supplier
            .update(code, name, contact_person, email, phone, address, is_active)
            .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.update(&supplier).await?;

        Ok(supplier)
    }
}
