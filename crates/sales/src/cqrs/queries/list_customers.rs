use crate::{domain::customer::Customer, ports::customer_repository::CustomerRepository};
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 20;

pub struct ListCustomersQuery {
    /// Awalan kode atau nama; `None` berarti semua customer.
    pub search: Option<String>,
    pub limit: u32,
    pub offset: u32,
}

pub struct ListCustomersHandler<'a> {
    repo: &'a dyn CustomerRepository,
}

impl<'a> ListCustomersHandler<'a> {
    pub fn new(repo: &'a dyn CustomerRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: ListCustomersQuery) -> Result<Vec<Customer>, AppError> {
        self.repo
            .list(query.search.as_deref(), query.limit, query.offset)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn list_customers_menyaring_dengan_pencarian() {
        let repo = crate::ports::testing::FakeCustomerRepository::new();
        for (code, name) in [("C1", "Budi"), ("C2", "Ani")] {
            let customer = Customer::new(code, name, None, None, None, None).expect("data valid");
            repo.create(&customer).await.expect("seed");
        }

        let handler = ListCustomersHandler::new(&repo);
        let items = handler
            .handle(ListCustomersQuery {
                search: Some("  bud  ".into()),
                limit: 20,
                offset: 0,
            })
            .await
            .expect("query harus sukses");

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].code, "C1");
    }
}
