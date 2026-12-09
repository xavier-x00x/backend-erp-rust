use crate::domain::store::Store;
use crate::domain::warehouse::Warehouse;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct CreateStoreRequest {
    pub code: String,
    pub name: String,
    pub address: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateStoreRequest {
    pub code: String,
    pub name: String,
    pub address: Option<String>,
    pub is_active: bool,
}

#[derive(serde::Serialize)]
pub struct StoreResponse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub address: Option<String>,
    pub is_active: bool,
}
impl From<&Store> for StoreResponse {
    fn from(s: &Store) -> Self {
        Self {
            id: s.id,
            code: s.code.clone(),
            name: s.name.clone(),
            address: s.address.clone(),
            is_active: s.is_active,
        }
    }
}

#[derive(Deserialize)]
pub struct CreateWarehouseRequest {
    pub store_id: Uuid,
    pub code: String,
    pub name: String,
}

#[derive(Deserialize)]
pub struct UpdateWarehouseRequest {
    pub store_id: Uuid,
    pub code: String,
    pub name: String,
    pub is_active: bool,
}

#[derive(serde::Serialize)]
pub struct WarehouseResponse {
    pub id: Uuid,
    pub store_id: Option<Uuid>,
    pub code: String,
    pub name: String,
    pub is_active: bool,
}
impl From<&Warehouse> for WarehouseResponse {
    fn from(w: &Warehouse) -> Self {
        Self {
            id: w.id,
            store_id: w.store_id,
            code: w.code.clone(),
            name: w.name.clone(),
            is_active: w.is_active,
        }
    }
}

#[derive(serde::Deserialize)]
pub struct CreateWorkCenterRequest {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(serde::Deserialize)]
pub struct UpdateWorkCenterRequest {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
}

#[derive(serde::Serialize)]
pub struct WorkCenterResponse {
    pub id: uuid::Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
}
impl From<&crate::domain::work_center::WorkCenter> for WorkCenterResponse {
    fn from(w: &crate::domain::work_center::WorkCenter) -> Self {
        Self {
            id: w.id,
            code: w.code.clone(),
            name: w.name.clone(),
            description: w.description.clone(),
            is_active: w.is_active,
        }
    }
}

#[derive(serde::Deserialize)]
pub struct CreateStockAdjustmentRequest {
    pub warehouse_id: uuid::Uuid,
    pub product_id: uuid::Uuid,
    pub quantity: i32,
    pub reason: String,
    pub reference_number: Option<String>,
    pub adjusted_by: Option<uuid::Uuid>,
    pub notes: Option<String>,
}

#[derive(serde::Serialize)]
pub struct StockAdjustmentResponse {
    pub id: uuid::Uuid,
    pub warehouse_id: uuid::Uuid,
    pub product_id: uuid::Uuid,
    pub quantity: i32,
    pub reason: String,
    pub reference_number: Option<String>,
    pub adjusted_by: Option<uuid::Uuid>,
    pub notes: Option<String>,
}
impl From<&crate::domain::stock_adjustment::StockAdjustment> for StockAdjustmentResponse {
    fn from(s: &crate::domain::stock_adjustment::StockAdjustment) -> Self {
        Self {
            id: s.id,
            warehouse_id: s.warehouse_id,
            product_id: s.product_id,
            quantity: s.quantity,
            reason: s.reason.clone(),
            reference_number: s.reference_number.clone(),
            adjusted_by: s.adjusted_by,
            notes: s.notes.clone(),
        }
    }
}

#[derive(serde::Deserialize)]
pub struct CreateStockDisposalRequest {
    pub warehouse_id: uuid::Uuid,
    pub product_id: uuid::Uuid,
    pub quantity: i32,
    pub reason: String,
    pub reference_number: Option<String>,
    pub disposed_by: Option<uuid::Uuid>,
    pub notes: Option<String>,
}

#[derive(serde::Serialize)]
pub struct StockDisposalResponse {
    pub id: uuid::Uuid,
    pub warehouse_id: uuid::Uuid,
    pub product_id: uuid::Uuid,
    pub quantity: i32,
    pub reason: String,
    pub reference_number: Option<String>,
    pub disposed_by: Option<uuid::Uuid>,
    pub notes: Option<String>,
}
impl From<&crate::domain::stock_disposal::StockDisposal> for StockDisposalResponse {
    fn from(s: &crate::domain::stock_disposal::StockDisposal) -> Self {
        Self {
            id: s.id,
            warehouse_id: s.warehouse_id,
            product_id: s.product_id,
            quantity: s.quantity,
            reason: s.reason.clone(),
            reference_number: s.reference_number.clone(),
            disposed_by: s.disposed_by,
            notes: s.notes.clone(),
        }
    }
}

#[derive(serde::Deserialize)]
pub struct CreateStockOpnameRequest {
    pub warehouse_id: uuid::Uuid,
    pub product_id: uuid::Uuid,
    pub physical_count: i32,
    pub system_count: i32,
    pub checked_by: Option<uuid::Uuid>,
    pub notes: Option<String>,
}

#[derive(serde::Serialize)]
pub struct StockOpnameResponse {
    pub id: uuid::Uuid,
    pub warehouse_id: uuid::Uuid,
    pub product_id: uuid::Uuid,
    pub physical_count: i32,
    pub system_count: i32,
    pub variance: i32,
    pub checked_by: Option<uuid::Uuid>,
    pub status: String,
    pub notes: Option<String>,
}
impl From<&crate::domain::stock_opname::StockOpname> for StockOpnameResponse {
    fn from(s: &crate::domain::stock_opname::StockOpname) -> Self {
        Self {
            id: s.id,
            warehouse_id: s.warehouse_id,
            product_id: s.product_id,
            physical_count: s.physical_count,
            system_count: s.system_count,
            variance: s.variance,
            checked_by: s.checked_by,
            status: s.status.clone(),
            notes: s.notes.clone(),
        }
    }
}

#[derive(serde::Deserialize)]
pub struct CreateProductionBatchRequest {
    pub product_id: uuid::Uuid,
    pub batch_number: String,
    pub quantity_planned: i32,
    pub quantity_produced: Option<i32>,
    pub start_date: Option<jiff::Timestamp>,
    pub end_date: Option<jiff::Timestamp>,
    pub work_center_id: Option<uuid::Uuid>,
}

#[derive(serde::Serialize)]
pub struct ProductionBatchResponse {
    pub id: uuid::Uuid,
    pub product_id: uuid::Uuid,
    pub batch_number: String,
    pub quantity_planned: i32,
    pub quantity_produced: i32,
    pub start_date: Option<jiff::Timestamp>,
    pub end_date: Option<jiff::Timestamp>,
    pub status: String,
    pub work_center_id: Option<uuid::Uuid>,
}
impl From<&crate::domain::production_batch::ProductionBatch> for ProductionBatchResponse {
    fn from(b: &crate::domain::production_batch::ProductionBatch) -> Self {
        Self {
            id: b.id,
            product_id: b.product_id,
            batch_number: b.batch_number.clone(),
            quantity_planned: b.quantity_planned,
            quantity_produced: b.quantity_produced,
            start_date: b.start_date,
            end_date: b.end_date,
            status: b.status.clone(),
            work_center_id: b.work_center_id,
        }
    }
}

#[derive(serde::Deserialize)]
pub struct CreateMonthlyApBalanceRequest {
    pub warehouse_id: uuid::Uuid,
    pub month: jiff::civil::Date,
    pub total_amount: bigdecimal::BigDecimal,
    pub paid_amount: bigdecimal::BigDecimal,
}

#[derive(serde::Serialize)]
pub struct MonthlyApBalanceResponse {
    pub id: uuid::Uuid,
    pub warehouse_id: uuid::Uuid,
    pub month: jiff::civil::Date,
    pub total_amount: bigdecimal::BigDecimal,
    pub paid_amount: bigdecimal::BigDecimal,
    pub remaining_amount: bigdecimal::BigDecimal,
}
impl From<&crate::domain::monthly_ap_balance::MonthlyApBalance> for MonthlyApBalanceResponse {
    fn from(b: &crate::domain::monthly_ap_balance::MonthlyApBalance) -> Self {
        Self {
            id: b.id,
            warehouse_id: b.warehouse_id,
            month: b.month,
            total_amount: b.total_amount.clone(),
            paid_amount: b.paid_amount.clone(),
            remaining_amount: b.remaining_amount.clone(),
        }
    }
}
