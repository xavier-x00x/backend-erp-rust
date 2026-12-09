use crate::domain::supplier::Supplier;
use crate::ports::supplier_repository::SupplierRepository;
use shared::error::AppError;

pub struct CreateSupplierCommand {
    pub code: String,
    pub name: String,
    pub contact_person: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
}

pub struct CreateSupplierHandler<'a> {
    repo: &'a dyn SupplierRepository,
}

impl<'a> CreateSupplierHandler<'a> {
    pub fn new(repo: &'a dyn SupplierRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: CreateSupplierCommand) -> Result<Supplier, AppError> {
        let supplier = Supplier::new(
            cmd.code,
            cmd.name,
            cmd.contact_person,
            cmd.email,
            cmd.phone,
            cmd.address,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.create(&supplier).await?;

        Ok(supplier)
    }
}
