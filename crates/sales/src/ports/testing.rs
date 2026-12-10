//! Implementasi palsu repository untuk test unit tanpa database.

use std::sync::Mutex;

use shared::error::AppError;
use uuid::Uuid;

use crate::{domain::customer::Customer, ports::customer_repository::CustomerRepository};

/// Repository in-memory. Cukup untuk menguji handler; bukan untuk produksi.
#[derive(Default)]
pub struct FakeCustomerRepository {
    customers: Mutex<Vec<Customer>>,
}

impl FakeCustomerRepository {
    /// Membuat repository kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Jumlah baris tersimpan, dipakai assertion test.
    pub fn len(&self) -> usize {
        self.customers
            .lock()
            .expect("mutex test tidak poison")
            .len()
    }

    /// Benar bila belum ada baris tersimpan.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn cocok(customer: &Customer, kata: &str) -> bool {
        customer.code.to_lowercase().starts_with(kata)
            || customer.name.to_lowercase().starts_with(kata)
    }
}

#[async_trait::async_trait]
impl CustomerRepository for FakeCustomerRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Customer>, AppError> {
        let customers = self.customers.lock().expect("mutex test tidak poison");

        Ok(customers.iter().find(|item| item.id == id).cloned())
    }

    async fn find_by_code(&self, code: &str) -> Result<Option<Customer>, AppError> {
        let customers = self.customers.lock().expect("mutex test tidak poison");
        let dicari = code.trim();

        Ok(customers.iter().find(|item| item.code == dicari).cloned())
    }

    async fn list(
        &self,
        search: Option<&str>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Customer>, AppError> {
        let customers = self.customers.lock().expect("mutex test tidak poison");
        let kata = search.map(|value| value.trim().to_lowercase());

        Ok(customers
            .iter()
            .filter(|item| {
                kata.as_deref()
                    .filter(|kata| !kata.is_empty())
                    .is_none_or(|kata| Self::cocok(item, kata))
            })
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }

    async fn create(&self, customer: &Customer) -> Result<(), AppError> {
        self.customers
            .lock()
            .expect("mutex test tidak poison")
            .push(customer.clone());

        Ok(())
    }

    async fn update(&self, customer: &Customer) -> Result<(), AppError> {
        let mut customers = self.customers.lock().expect("mutex test tidak poison");

        match customers.iter_mut().find(|item| item.id == customer.id) {
            Some(existing) => {
                *existing = customer.clone();
                Ok(())
            }
            None => Err(AppError::not_found("customer tidak ditemukan")),
        }
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let mut customers = self.customers.lock().expect("mutex test tidak poison");

        match customers.iter_mut().find(|item| item.id == id) {
            Some(customer) => {
                customer.is_active = active;
                Ok(())
            }
            None => Err(AppError::not_found("customer tidak ditemukan")),
        }
    }
}
