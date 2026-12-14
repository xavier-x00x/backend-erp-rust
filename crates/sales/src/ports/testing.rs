//! Implementasi palsu repository untuk test unit tanpa database.

use std::sync::Mutex;

use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

use crate::{
    domain::customer::Customer,
    domain::pos_register::PosRegister,
    domain::pos_session::{PosSession, PosSessionStatus},
    ports::customer_repository::CustomerRepository,
    ports::pos_register_repository::PosRegisterRepository,
    ports::pos_session_repository::PosSessionRepository,
};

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

/// Repository in-memory untuk register kasir. Cukup untuk menguji handler;
/// bukan untuk produksi.
#[derive(Default)]
pub struct FakePosRegisterRepository {
    registers: Mutex<Vec<PosRegister>>,
}

impl FakePosRegisterRepository {
    /// Membuat repository kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Jumlah baris tersimpan, dipakai assertion test.
    pub fn len(&self) -> usize {
        self.registers
            .lock()
            .expect("mutex test tidak poison")
            .len()
    }

    /// Benar bila belum ada baris tersimpan.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[async_trait::async_trait]
impl PosRegisterRepository for FakePosRegisterRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PosRegister>, AppError> {
        let registers = self.registers.lock().expect("mutex test tidak poison");

        Ok(registers.iter().find(|item| item.id == id).cloned())
    }

    async fn find_by_code(&self, code: &str) -> Result<Option<PosRegister>, AppError> {
        let registers = self.registers.lock().expect("mutex test tidak poison");
        let dicari = code.trim();

        Ok(registers.iter().find(|item| item.code == dicari).cloned())
    }

    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<PosRegister>, AppError> {
        let registers = self.registers.lock().expect("mutex test tidak poison");

        Ok(registers
            .iter()
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }

    async fn create(&self, register: &PosRegister) -> Result<(), AppError> {
        self.registers
            .lock()
            .expect("mutex test tidak poison")
            .push(register.clone());

        Ok(())
    }

    async fn update(&self, register: &PosRegister) -> Result<(), AppError> {
        let mut registers = self.registers.lock().expect("mutex test tidak poison");

        match registers.iter_mut().find(|item| item.id == register.id) {
            Some(existing) => {
                *existing = register.clone();
                Ok(())
            }
            None => Err(AppError::not_found("register tidak ditemukan")),
        }
    }

    async fn find_by_id_for_update(
        &self,
        _uow: &mut UnitOfWork<'_>,
        id: Uuid,
    ) -> Result<Option<PosRegister>, AppError> {
        // Repository palsu tidak punya transaksi; kunci baris tidak relevan.
        self.find_by_id(id).await
    }
}

/// Repository in-memory untuk sesi kasir. Cukup untuk menguji handler;
/// bukan untuk produksi.
#[derive(Default)]
pub struct FakePosSessionRepository {
    sessions: Mutex<Vec<PosSession>>,
}

impl FakePosSessionRepository {
    /// Membuat repository kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Jumlah baris tersimpan, dipakai assertion test.
    pub fn len(&self) -> usize {
        self.sessions.lock().expect("mutex test tidak poison").len()
    }

    /// Benar bila belum ada baris tersimpan.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Menyimpan sesi langsung tanpa transaksi; hanya untuk menyiapkan test.
    pub async fn seed(&self, session: &PosSession) {
        self.sessions
            .lock()
            .expect("mutex test tidak poison")
            .push(session.clone());
    }
}

#[async_trait::async_trait]
impl PosSessionRepository for FakePosSessionRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PosSession>, AppError> {
        let sessions = self.sessions.lock().expect("mutex test tidak poison");

        Ok(sessions.iter().find(|item| item.id == id).cloned())
    }

    async fn find_open_by_register(
        &self,
        _uow: &mut UnitOfWork<'_>,
        register_id: Uuid,
    ) -> Result<Option<PosSession>, AppError> {
        let sessions = self.sessions.lock().expect("mutex test tidak poison");

        Ok(sessions
            .iter()
            .find(|item| {
                item.pos_register_id == register_id && item.status == PosSessionStatus::Open
            })
            .cloned())
    }

    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<PosSession>, AppError> {
        let sessions = self.sessions.lock().expect("mutex test tidak poison");

        Ok(sessions
            .iter()
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }

    async fn create(
        &self,
        _uow: &mut UnitOfWork<'_>,
        session: &PosSession,
    ) -> Result<(), AppError> {
        self.seed(session).await;

        Ok(())
    }

    async fn find_by_id_for_update(
        &self,
        _uow: &mut UnitOfWork<'_>,
        id: Uuid,
    ) -> Result<Option<PosSession>, AppError> {
        // Repository palsu tidak punya transaksi; kunci baris tidak relevan.
        self.find_by_id(id).await
    }

    async fn update(
        &self,
        _uow: &mut UnitOfWork<'_>,
        session: &PosSession,
    ) -> Result<(), AppError> {
        let mut sessions = self.sessions.lock().expect("mutex test tidak poison");

        match sessions.iter_mut().find(|item| item.id == session.id) {
            Some(existing) => {
                *existing = session.clone();
                Ok(())
            }
            None => Err(AppError::not_found("sesi tidak ditemukan")),
        }
    }

    async fn add_expected_cash(
        &self,
        _uow: &mut UnitOfWork<'_>,
        id: Uuid,
        amount: &bigdecimal::BigDecimal,
    ) -> Result<(), AppError> {
        let mut sessions = self.sessions.lock().expect("mutex test tidak poison");

        match sessions.iter_mut().find(|item| item.id == id) {
            Some(session) if session.status == PosSessionStatus::Open => {
                session.expected_cash += amount;
                Ok(())
            }
            Some(_) => Err(AppError::conflict("sesi sudah ditutup")),
            None => Err(AppError::not_found("sesi tidak ditemukan")),
        }
    }

    async fn subtract_expected_cash(
        &self,
        _uow: &mut UnitOfWork<'_>,
        id: Uuid,
        amount: &bigdecimal::BigDecimal,
    ) -> Result<(), AppError> {
        let mut sessions = self.sessions.lock().expect("mutex test tidak poison");

        match sessions.iter_mut().find(|item| item.id == id) {
            Some(session) if session.status == PosSessionStatus::Open => {
                session.expected_cash -= amount;
                Ok(())
            }
            Some(_) => Err(AppError::conflict("sesi sudah ditutup")),
            None => Err(AppError::not_found("sesi tidak ditemukan")),
        }
    }
}

/// Repository in-memory untuk point exclusion. Cukup untuk menguji handler.
#[derive(Default)]
pub struct FakePointExclusionRepository {
    items: Mutex<Vec<crate::domain::point_exclusion::PointExclusion>>,
}

impl FakePointExclusionRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.items.lock().expect("mutex test tidak poison").len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[async_trait::async_trait]
impl crate::ports::point_exclusion_repository::PointExclusionRepository
    for FakePointExclusionRepository
{
    async fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<crate::domain::point_exclusion::PointExclusion>, AppError> {
        let items = self.items.lock().expect("mutex test tidak poison");
        Ok(items.iter().find(|item| item.id == id).cloned())
    }

    async fn list(
        &self,
        store_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<crate::domain::point_exclusion::PointExclusion>, AppError> {
        let items = self.items.lock().expect("mutex test tidak poison");
        Ok(items
            .iter()
            .filter(|item| match store_id {
                Some(sid) => item.store_id == Some(sid) || item.store_id.is_none(),
                None => true,
            })
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }

    async fn create(
        &self,
        _uow: &mut shared::uow::UnitOfWork<'_>,
        pe: &crate::domain::point_exclusion::PointExclusion,
    ) -> Result<(), AppError> {
        self.items
            .lock()
            .expect("mutex test tidak poison")
            .push(pe.clone());
        Ok(())
    }

    async fn set_active(
        &self,
        _uow: &mut shared::uow::UnitOfWork<'_>,
        id: Uuid,
        active: bool,
    ) -> Result<(), AppError> {
        let mut items = self.items.lock().expect("mutex test tidak poison");
        match items.iter_mut().find(|item| item.id == id) {
            Some(item) => {
                item.is_active = active;
                Ok(())
            }
            None => Err(AppError::not_found("point exclusion tidak ditemukan")),
        }
    }
}
