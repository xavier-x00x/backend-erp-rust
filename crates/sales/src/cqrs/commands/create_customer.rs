use crate::{domain::customer::Customer, ports::customer_repository::CustomerRepository};
use shared::error::AppError;

pub struct CreateCustomerCommand {
    pub code: String,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub tax_id: Option<String>,
}

pub struct CreateCustomerHandler<'a> {
    repo: &'a dyn CustomerRepository,
}

impl<'a> CreateCustomerHandler<'a> {
    pub fn new(repo: &'a dyn CustomerRepository) -> Self {
        Self { repo }
    }

    /// Menyimpan customer baru. Kode duplikat ditolak sebagai `409` sebelum
    /// `INSERT`; unique index `uq_customers_code` tetap menjadi pengaman
    /// terakhir (repository menerjemahkan error 1062).
    pub async fn handle(&self, cmd: CreateCustomerCommand) -> Result<Customer, AppError> {
        let customer = Customer::new(
            cmd.code,
            cmd.name,
            cmd.email,
            cmd.phone,
            cmd.address,
            cmd.tax_id,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        if self.repo.find_by_code(&customer.code).await?.is_some() {
            return Err(AppError::conflict("kode customer sudah dipakai"));
        }

        self.repo.create(&customer).await?;

        Ok(customer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeCustomerRepository;

    fn command(code: &str, name: &str) -> CreateCustomerCommand {
        CreateCustomerCommand {
            code: code.into(),
            name: name.into(),
            email: None,
            phone: None,
            address: None,
            tax_id: None,
        }
    }

    #[tokio::test]
    async fn create_customer_menyimpan_customer_baru() {
        let repo = FakeCustomerRepository::new();
        let handler = CreateCustomerHandler::new(&repo);

        let customer = handler
            .handle(command("  CUST-001  ", "  Budi  "))
            .await
            .expect("pembuatan harus sukses");

        assert_eq!(repo.len(), 1);
        assert_eq!(customer.code, "CUST-001");
        assert_eq!(customer.name, "Budi");
    }

    #[tokio::test]
    async fn create_customer_menolak_nama_kosong() {
        let repo = FakeCustomerRepository::new();
        let handler = CreateCustomerHandler::new(&repo);

        let err = handler
            .handle(command("CUST-001", "   "))
            .await
            .expect_err("nama kosong harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
        assert_eq!(repo.len(), 0);
    }

    #[tokio::test]
    async fn create_customer_menolak_kode_duplikat() {
        let repo = FakeCustomerRepository::new();
        let handler = CreateCustomerHandler::new(&repo);

        handler
            .handle(command("CUST-001", "Budi"))
            .await
            .expect("pembuatan pertama harus sukses");

        let err = handler
            .handle(command("  CUST-001 ", "Ani"))
            .await
            .expect_err("kode sama harus ditolak");

        assert!(matches!(err, AppError::Conflict(_)));
        assert_eq!(repo.len(), 1);
    }
}
