use crate::domain::chart_of_account::ChartOfAccount;
use crate::ports::chart_of_account_repository::ChartOfAccountRepository;
use shared::error::AppError;
use std::sync::Mutex;
use uuid::Uuid;

#[derive(Default)]
pub struct FakeChartOfAccountRepository {
    items: Mutex<Vec<ChartOfAccount>>,
}
impl FakeChartOfAccountRepository {
    pub fn new() -> Self {
        Self::default()
    }
}
#[async_trait::async_trait]
impl ChartOfAccountRepository for FakeChartOfAccountRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ChartOfAccount>, AppError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|x| x.id == id)
            .cloned())
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<ChartOfAccount>, AppError> {
        let v = self.items.lock().unwrap();
        Ok(v.iter()
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }
    async fn create(&self, item: &ChartOfAccount) -> Result<(), AppError> {
        self.items.lock().unwrap().push(item.clone());
        Ok(())
    }
    async fn update(&self, item: &ChartOfAccount) -> Result<(), AppError> {
        let mut v = self.items.lock().unwrap();
        let pos = v
            .iter()
            .position(|x| x.id == item.id)
            .ok_or_else(|| AppError::not_found("chart of account tidak ditemukan"))?;
        v[pos] = item.clone();
        Ok(())
    }
    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let mut v = self.items.lock().unwrap();
        let item = v
            .iter_mut()
            .find(|x| x.id == id)
            .ok_or_else(|| AppError::not_found("chart of account tidak ditemukan"))?;
        item.is_active = active;
        Ok(())
    }
}

use crate::domain::account_mapping::AccountMapping;
use crate::domain::journal_entry::JournalEntry;
use crate::domain::payment_method::PaymentMethod;
use crate::ports::account_mapping_repository::AccountMappingRepository;
use crate::ports::journal_entry_repository::JournalEntryRepository;
use crate::ports::payment_method_repository::PaymentMethodRepository;

#[derive(Default)]
pub struct FakePaymentMethodRepository {
    items: Mutex<Vec<PaymentMethod>>,
}
impl FakePaymentMethodRepository {
    pub fn new() -> Self {
        Self::default()
    }
}
#[async_trait::async_trait]
impl PaymentMethodRepository for FakePaymentMethodRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PaymentMethod>, AppError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|x| x.id == id)
            .cloned())
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<PaymentMethod>, AppError> {
        let v = self.items.lock().unwrap();
        Ok(v.iter()
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }
    async fn create(&self, item: &PaymentMethod) -> Result<(), AppError> {
        self.items.lock().unwrap().push(item.clone());
        Ok(())
    }
    async fn update(&self, item: &PaymentMethod) -> Result<(), AppError> {
        let mut v = self.items.lock().unwrap();
        let pos = v
            .iter()
            .position(|x| x.id == item.id)
            .ok_or_else(|| AppError::not_found("metode pembayaran tidak ditemukan"))?;
        v[pos] = item.clone();
        Ok(())
    }
    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let mut v = self.items.lock().unwrap();
        let item = v
            .iter_mut()
            .find(|x| x.id == id)
            .ok_or_else(|| AppError::not_found("metode pembayaran tidak ditemukan"))?;
        item.is_active = active;
        Ok(())
    }
}

#[derive(Default)]
pub struct FakeAccountMappingRepository {
    items: Mutex<Vec<AccountMapping>>,
}
impl FakeAccountMappingRepository {
    pub fn new() -> Self {
        Self::default()
    }
}
#[async_trait::async_trait]
impl AccountMappingRepository for FakeAccountMappingRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<AccountMapping>, AppError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|x| x.id == id)
            .cloned())
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<AccountMapping>, AppError> {
        let v = self.items.lock().unwrap();
        Ok(v.iter()
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }
    async fn create(&self, item: &AccountMapping) -> Result<(), AppError> {
        self.items.lock().unwrap().push(item.clone());
        Ok(())
    }
}

#[derive(Default)]
pub struct FakeJournalEntryRepository {
    items: Mutex<Vec<JournalEntry>>,
}
impl FakeJournalEntryRepository {
    pub fn new() -> Self {
        Self::default()
    }
}
#[async_trait::async_trait]
impl JournalEntryRepository for FakeJournalEntryRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<JournalEntry>, AppError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|x| x.id == id)
            .cloned())
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<JournalEntry>, AppError> {
        let v = self.items.lock().unwrap();
        Ok(v.iter()
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }
    async fn create(&self, item: &JournalEntry) -> Result<(), AppError> {
        self.items.lock().unwrap().push(item.clone());
        Ok(())
    }
}

use crate::domain::journal_entry_line::JournalEntryLine;
use crate::ports::journal_entry_line_repository::JournalEntryLineRepository;

#[derive(Default)]
pub struct FakeJournalEntryLineRepository {
    items: Mutex<Vec<JournalEntryLine>>,
}
impl FakeJournalEntryLineRepository {
    pub fn new() -> Self {
        Self::default()
    }
}
#[async_trait::async_trait]
impl JournalEntryLineRepository for FakeJournalEntryLineRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<JournalEntryLine>, AppError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|x| x.id == id)
            .cloned())
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<JournalEntryLine>, AppError> {
        let v = self.items.lock().unwrap();
        Ok(v.iter()
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }
    async fn create(&self, item: &JournalEntryLine) -> Result<(), AppError> {
        self.items.lock().unwrap().push(item.clone());
        Ok(())
    }
}

use crate::domain::financial_report_snapshot::FinancialReportSnapshot;
use crate::ports::financial_report_snapshot_repository::FinancialReportSnapshotRepository;

#[derive(Default)]
pub struct FakeFinancialReportSnapshotRepository {
    items: Mutex<Vec<FinancialReportSnapshot>>,
}
impl FakeFinancialReportSnapshotRepository {
    pub fn new() -> Self {
        Self::default()
    }
}
#[async_trait::async_trait]
impl FinancialReportSnapshotRepository for FakeFinancialReportSnapshotRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<FinancialReportSnapshot>, AppError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|x| x.id == id)
            .cloned())
    }
    async fn list(
        &self,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<FinancialReportSnapshot>, AppError> {
        let v = self.items.lock().unwrap();
        Ok(v.iter()
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }
    async fn create(&self, item: &FinancialReportSnapshot) -> Result<(), AppError> {
        self.items.lock().unwrap().push(item.clone());
        Ok(())
    }
}
