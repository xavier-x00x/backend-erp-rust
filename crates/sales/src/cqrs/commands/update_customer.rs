use crate::{domain::customer::Customer, ports::customer_repository::CustomerRepository};
use shared::error::AppError;
use uuid::Uuid;

pub struct UpdateCustomerCommand {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub tax_id: Option<String>,
    pub is_active: bool,
}

pub struct UpdateCustomerHandler<'a> {
    repo: &'a dyn CustomerRepository,
}

impl<'a> UpdateCustomerHandler<'a> {
    pub fn new(repo: &'a dyn CustomerRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: UpdateCustomerCommand) -> Result<Customer, AppError> {
        let mut customer = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("customer tidak ditemukan"))?;

        customer
            .update(
                cmd.code,
                cmd.name,
                cmd.email,
                cmd.phone,
                cmd.address,
                cmd.tax_id,
                cmd.is_active,
            )
            .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.update(&customer).await?;

        Ok(customer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeCustomerRepository;

    #[tokio::test]
    async fn update_customer_menyimpan_perubahan() {
        let repo = FakeCustomerRepository::new();
        let created = Customer::new("C1", "Budi", None, None, None, None).expect("data valid");
        repo.create(&created).await.expect("seed");

        let handler = UpdateCustomerHandler::new(&repo);
        let customer = handler
            .handle(UpdateCustomerCommand {
                id: created.id,
                code: "C1".into(),
                name: "  Budi Santoso  ".into(),
                email: None,
                phone: Some("0812".into()),
                address: None,
                tax_id: None,
                is_active: true,
            })
            .await
            .expect("update harus sukses");

        assert_eq!(customer.name, "Budi Santoso");
        assert_eq!(customer.phone.as_deref(), Some("0812"));
    }

    #[tokio::test]
    async fn update_customer_menolak_id_tidak_ada() {
        let repo = FakeCustomerRepository::new();
        let handler = UpdateCustomerHandler::new(&repo);

        let err = handler
            .handle(UpdateCustomerCommand {
                id: Uuid::now_v7(),
                code: "C1".into(),
                name: "Budi".into(),
                email: None,
                phone: None,
                address: None,
                tax_id: None,
                is_active: true,
            })
            .await
            .expect_err("id tidak ada harus ditolak");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
