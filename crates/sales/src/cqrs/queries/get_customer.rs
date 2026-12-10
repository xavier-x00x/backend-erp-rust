use crate::{domain::customer::Customer, ports::customer_repository::CustomerRepository};
use shared::error::AppError;
use uuid::Uuid;

pub struct GetCustomerQuery {
    pub id: Uuid,
}

pub struct GetCustomerHandler<'a> {
    repo: &'a dyn CustomerRepository,
}

impl<'a> GetCustomerHandler<'a> {
    pub fn new(repo: &'a dyn CustomerRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: GetCustomerQuery) -> Result<Customer, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("customer tidak ditemukan"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn get_customer_mengembalikan_data_atau_404() {
        let repo = crate::ports::testing::FakeCustomerRepository::new();
        let created = Customer::new("C1", "Budi", None, None, None, None).expect("data valid");
        repo.create(&created).await.expect("seed");

        let handler = GetCustomerHandler::new(&repo);
        let found = handler
            .handle(GetCustomerQuery { id: created.id })
            .await
            .expect("data harus ada");
        assert_eq!(found.code, "C1");

        let err = handler
            .handle(GetCustomerQuery { id: Uuid::now_v7() })
            .await
            .expect_err("data tidak ada harus 404");
        assert!(matches!(err, AppError::NotFound(_)));
    }
}
