use crate::domain::store::Store;
use crate::domain::warehouse::Warehouse;
use crate::ports::store_repository::StoreRepository;
use crate::ports::warehouse_repository::WarehouseRepository;
use shared::error::AppError;
use std::sync::Mutex;
use uuid::Uuid;

#[derive(Default)]
pub struct FakeStoreRepository {
    stores: Mutex<Vec<Store>>,
}
impl FakeStoreRepository {
    pub fn new() -> Self {
        Self::default()
    }
}
#[async_trait::async_trait]
impl StoreRepository for FakeStoreRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Store>, AppError> {
        Ok(self
            .stores
            .lock()
            .unwrap()
            .iter()
            .find(|s| s.id == id)
            .cloned())
    }
    async fn find_by_code(&self, code: &str) -> Result<Option<Store>, AppError> {
        Ok(self
            .stores
            .lock()
            .unwrap()
            .iter()
            .find(|s| s.code == code)
            .cloned())
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Store>, AppError> {
        let v = self.stores.lock().unwrap();
        Ok(v.iter()
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }
    async fn count(&self) -> Result<u64, AppError> {
        Ok(self.stores.lock().unwrap().len() as u64)
    }
    async fn create(&self, store: &Store) -> Result<(), AppError> {
        self.stores.lock().unwrap().push(store.clone());
        Ok(())
    }
    async fn update(&self, store: &Store) -> Result<(), AppError> {
        let mut v = self.stores.lock().unwrap();
        if let Some(i) = v.iter().position(|s| s.id == store.id) {
            v[i] = store.clone();
            Ok(())
        } else {
            Err(AppError::not_found("toko tidak ditemukan"))
        }
    }
    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let mut v = self.stores.lock().unwrap();
        let before = v.len();
        v.retain(|s| s.id != id);
        if v.len() == before {
            Err(AppError::not_found("toko tidak ditemukan"))
        } else {
            Ok(())
        }
    }
}

#[derive(Default)]
pub struct FakeWarehouseRepository {
    warehouses: Mutex<Vec<Warehouse>>,
}
impl FakeWarehouseRepository {
    pub fn new() -> Self {
        Self::default()
    }
}
#[async_trait::async_trait]
impl WarehouseRepository for FakeWarehouseRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Warehouse>, AppError> {
        Ok(self
            .warehouses
            .lock()
            .unwrap()
            .iter()
            .find(|w| w.id == id)
            .cloned())
    }
    async fn find_by_code(&self, code: &str) -> Result<Option<Warehouse>, AppError> {
        Ok(self
            .warehouses
            .lock()
            .unwrap()
            .iter()
            .find(|w| w.code == code)
            .cloned())
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Warehouse>, AppError> {
        let v = self.warehouses.lock().unwrap();
        Ok(v.iter()
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }
    async fn list_by_store(&self, store_id: Uuid) -> Result<Vec<Warehouse>, AppError> {
        Ok(self
            .warehouses
            .lock()
            .unwrap()
            .iter()
            .filter(|w| w.store_id == Some(store_id))
            .cloned()
            .collect())
    }
    async fn count(&self) -> Result<u64, AppError> {
        Ok(self.warehouses.lock().unwrap().len() as u64)
    }
    async fn create(&self, warehouse: &Warehouse) -> Result<(), AppError> {
        self.warehouses.lock().unwrap().push(warehouse.clone());
        Ok(())
    }
    async fn update(&self, warehouse: &Warehouse) -> Result<(), AppError> {
        let mut v = self.warehouses.lock().unwrap();
        if let Some(i) = v.iter().position(|w| w.id == warehouse.id) {
            v[i] = warehouse.clone();
            Ok(())
        } else {
            Err(AppError::not_found("gudang tidak ditemukan"))
        }
    }
    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let mut v = self.warehouses.lock().unwrap();
        let before = v.len();
        v.retain(|w| w.id != id);
        if v.len() == before {
            Err(AppError::not_found("gudang tidak ditemukan"))
        } else {
            Ok(())
        }
    }
}

use crate::domain::work_center::WorkCenter;
use crate::ports::work_center_repository::WorkCenterRepository;

#[derive(Default)]
pub struct FakeWorkCenterRepository {
    items: Mutex<Vec<WorkCenter>>,
}
impl FakeWorkCenterRepository {
    pub fn new() -> Self {
        Self::default()
    }
}
#[async_trait::async_trait]
impl WorkCenterRepository for FakeWorkCenterRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<WorkCenter>, AppError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|w| w.id == id)
            .cloned())
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<WorkCenter>, AppError> {
        let v = self.items.lock().unwrap();
        Ok(v.iter()
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }
    async fn create(&self, item: &WorkCenter) -> Result<(), AppError> {
        self.items.lock().unwrap().push(item.clone());
        Ok(())
    }
    async fn update(&self, item: &WorkCenter) -> Result<(), AppError> {
        let mut v = self.items.lock().unwrap();
        if let Some(i) = v.iter().position(|w| w.id == item.id) {
            v[i] = item.clone();
            Ok(())
        } else {
            Err(AppError::not_found("work center tidak ditemukan"))
        }
    }
    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let mut v = self.items.lock().unwrap();
        let before = v.len();
        v.retain(|w| w.id != id);
        if v.len() == before {
            Err(AppError::not_found("work center tidak ditemukan"))
        } else {
            Ok(())
        }
    }
}

use crate::domain::stock_adjustment::StockAdjustment;
use crate::ports::stock_adjustment_repository::StockAdjustmentRepository;

#[derive(Default)]
pub struct FakeStockAdjustmentRepository {
    items: Mutex<Vec<StockAdjustment>>,
}
impl FakeStockAdjustmentRepository {
    pub fn new() -> Self {
        Self::default()
    }
}
#[async_trait::async_trait]
impl StockAdjustmentRepository for FakeStockAdjustmentRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<StockAdjustment>, AppError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|x| x.id == id)
            .cloned())
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<StockAdjustment>, AppError> {
        let v = self.items.lock().unwrap();
        Ok(v.iter()
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }
    async fn create(
        &self,
        _uow: &mut shared::uow::UnitOfWork<'_>,
        item: &StockAdjustment,
    ) -> Result<(), AppError> {
        self.items.lock().unwrap().push(item.clone());
        Ok(())
    }
}

use crate::domain::stock_disposal::StockDisposal;
use crate::ports::stock_disposal_repository::StockDisposalRepository;

#[derive(Default)]
pub struct FakeStockDisposalRepository {
    items: Mutex<Vec<StockDisposal>>,
}
impl FakeStockDisposalRepository {
    pub fn new() -> Self {
        Self::default()
    }
}
#[async_trait::async_trait]
impl StockDisposalRepository for FakeStockDisposalRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<StockDisposal>, AppError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|x| x.id == id)
            .cloned())
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<StockDisposal>, AppError> {
        let v = self.items.lock().unwrap();
        Ok(v.iter()
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }
    async fn create(
        &self,
        _uow: &mut shared::uow::UnitOfWork<'_>,
        item: &StockDisposal,
    ) -> Result<(), AppError> {
        self.items.lock().unwrap().push(item.clone());
        Ok(())
    }
}

use crate::domain::stock_opname::StockOpname;
use crate::ports::stock_opname_repository::StockOpnameRepository;

#[derive(Default)]
pub struct FakeStockOpnameRepository {
    items: Mutex<Vec<StockOpname>>,
}
impl FakeStockOpnameRepository {
    pub fn new() -> Self {
        Self::default()
    }
}
#[async_trait::async_trait]
impl StockOpnameRepository for FakeStockOpnameRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<StockOpname>, AppError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|x| x.id == id)
            .cloned())
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<StockOpname>, AppError> {
        let v = self.items.lock().unwrap();
        Ok(v.iter()
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }
    async fn create(&self, item: &StockOpname) -> Result<(), AppError> {
        self.items.lock().unwrap().push(item.clone());
        Ok(())
    }
    async fn find_by_id_for_update(
        &self,
        _uow: &mut shared::uow::UnitOfWork<'_>,
        id: Uuid,
    ) -> Result<Option<StockOpname>, AppError> {
        self.find_by_id(id).await
    }
    async fn update(
        &self,
        _uow: &mut shared::uow::UnitOfWork<'_>,
        item: &StockOpname,
    ) -> Result<(), AppError> {
        let mut items = self.items.lock().unwrap();
        if let Some(existing) = items.iter_mut().find(|x| x.id == item.id) {
            *existing = item.clone();
        }
        Ok(())
    }
}

use crate::domain::production_batch::ProductionBatch;
use crate::ports::production_batch_repository::ProductionBatchRepository;

#[derive(Default)]
pub struct FakeProductionBatchRepository {
    items: Mutex<Vec<ProductionBatch>>,
}
impl FakeProductionBatchRepository {
    pub fn new() -> Self {
        Self::default()
    }
}
#[async_trait::async_trait]
impl ProductionBatchRepository for FakeProductionBatchRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ProductionBatch>, AppError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|x| x.id == id)
            .cloned())
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<ProductionBatch>, AppError> {
        let v = self.items.lock().unwrap();
        Ok(v.iter()
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }
    async fn create(&self, item: &ProductionBatch) -> Result<(), AppError> {
        self.items.lock().unwrap().push(item.clone());
        Ok(())
    }
    async fn create_in_uow(
        &self,
        _uow: &mut shared::uow::UnitOfWork<'_>,
        item: &ProductionBatch,
    ) -> Result<(), AppError> {
        self.create(item).await
    }
    async fn find_by_id_for_update(
        &self,
        _uow: &mut shared::uow::UnitOfWork<'_>,
        id: Uuid,
    ) -> Result<Option<ProductionBatch>, AppError> {
        self.find_by_id(id).await
    }
    async fn update(
        &self,
        _uow: &mut shared::uow::UnitOfWork<'_>,
        item: &ProductionBatch,
    ) -> Result<(), AppError> {
        let mut items = self.items.lock().unwrap();
        if let Some(existing) = items.iter_mut().find(|x| x.id == item.id) {
            *existing = item.clone();
        }
        Ok(())
    }
    async fn list_outputs(
        &self,
        _uow: &mut shared::uow::UnitOfWork<'_>,
        batch_id: Uuid,
    ) -> Result<Vec<crate::domain::production_batch::ProductionBatchOutput>, AppError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .filter(|x| x.id == batch_id)
            .flat_map(|x| x.outputs.clone())
            .collect())
    }
    async fn set_output_actual_qty(
        &self,
        _uow: &mut shared::uow::UnitOfWork<'_>,
        output_id: Uuid,
        actual_qty: bigdecimal::BigDecimal,
    ) -> Result<(), AppError> {
        let mut items = self.items.lock().unwrap();
        for batch in items.iter_mut() {
            if let Some(output) = batch.outputs.iter_mut().find(|o| o.id == output_id) {
                output.actual_qty = actual_qty;
                return Ok(());
            }
        }
        Err(AppError::not_found("output batch produksi tidak ditemukan"))
    }
    async fn list_components(
        &self,
        _uow: &mut shared::uow::UnitOfWork<'_>,
        _product_id: Uuid,
    ) -> Result<Vec<(Uuid, bigdecimal::BigDecimal, bigdecimal::BigDecimal)>, AppError> {
        Ok(vec![])
    }
}

use crate::domain::monthly_ap_balance::MonthlyApBalance;
use crate::ports::monthly_ap_balance_repository::MonthlyApBalanceRepository;

#[derive(Default)]
pub struct FakeMonthlyApBalanceRepository {
    items: Mutex<Vec<MonthlyApBalance>>,
}
impl FakeMonthlyApBalanceRepository {
    pub fn new() -> Self {
        Self::default()
    }
}
#[async_trait::async_trait]
impl MonthlyApBalanceRepository for FakeMonthlyApBalanceRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<MonthlyApBalance>, AppError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|x| x.id == id)
            .cloned())
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<MonthlyApBalance>, AppError> {
        let v = self.items.lock().unwrap();
        Ok(v.iter()
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }
    async fn create(&self, item: &MonthlyApBalance) -> Result<(), AppError> {
        self.items.lock().unwrap().push(item.clone());
        Ok(())
    }
}
