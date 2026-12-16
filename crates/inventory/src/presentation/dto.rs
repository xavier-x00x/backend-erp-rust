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
    pub store_id: Option<Uuid>,
    pub code: String,
    pub name: String,
}

#[derive(Deserialize)]
pub struct UpdateWarehouseRequest {
    pub store_id: Option<Uuid>,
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
    pub quantity: bigdecimal::BigDecimal,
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
    pub quantity: bigdecimal::BigDecimal,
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
            quantity: s.quantity.clone(),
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
    pub quantity: bigdecimal::BigDecimal,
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
    pub quantity: bigdecimal::BigDecimal,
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
            quantity: s.quantity.clone(),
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
    pub physical_count: bigdecimal::BigDecimal,
    pub system_count: bigdecimal::BigDecimal,
    pub checked_by: Option<uuid::Uuid>,
    pub notes: Option<String>,
}

#[derive(serde::Serialize)]
pub struct StockOpnameResponse {
    pub id: uuid::Uuid,
    pub warehouse_id: uuid::Uuid,
    pub product_id: uuid::Uuid,
    pub physical_count: bigdecimal::BigDecimal,
    pub system_count: bigdecimal::BigDecimal,
    pub variance: bigdecimal::BigDecimal,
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
            physical_count: s.physical_count.clone(),
            system_count: s.system_count.clone(),
            variance: s.variance.clone(),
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
    pub quantity_planned: bigdecimal::BigDecimal,
    pub quantity_produced: Option<bigdecimal::BigDecimal>,
    pub start_date: Option<jiff::Timestamp>,
    pub end_date: Option<jiff::Timestamp>,
    pub work_center_id: Option<uuid::Uuid>,
    pub warehouse_id: Option<uuid::Uuid>,
}

#[derive(serde::Serialize)]
pub struct ProductionBatchResponse {
    pub id: uuid::Uuid,
    pub product_id: uuid::Uuid,
    pub batch_number: String,
    pub quantity_planned: bigdecimal::BigDecimal,
    pub quantity_produced: bigdecimal::BigDecimal,
    pub start_date: Option<jiff::Timestamp>,
    pub end_date: Option<jiff::Timestamp>,
    pub status: String,
    pub work_center_id: Option<uuid::Uuid>,
    pub warehouse_id: Option<uuid::Uuid>,
}
impl From<&crate::domain::production_batch::ProductionBatch> for ProductionBatchResponse {
    fn from(b: &crate::domain::production_batch::ProductionBatch) -> Self {
        Self {
            id: b.id,
            product_id: b.product_id,
            batch_number: b.batch_number.clone(),
            quantity_planned: b.quantity_planned.clone(),
            quantity_produced: b.quantity_produced.clone(),
            start_date: b.start_date,
            end_date: b.end_date,
            status: b.status.clone(),
            work_center_id: b.work_center_id,
            warehouse_id: b.warehouse_id,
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

#[derive(serde::Deserialize)]
pub struct CreateStockTransferItemRequest {
    pub product_id: uuid::Uuid,
    pub product_name: String,
    pub uom_id: uuid::Uuid,
    pub uom_code: String,
    pub qty_requested: bigdecimal::BigDecimal,
    pub qty_sent: bigdecimal::BigDecimal,
    pub notes: Option<String>,
}

#[derive(serde::Deserialize)]
pub struct CreateStockTransferRequest {
    pub from_warehouse_id: uuid::Uuid,
    pub to_warehouse_id: uuid::Uuid,
    pub transfer_date: jiff::Timestamp,
    pub driver_name: Option<String>,
    pub vehicle_number: Option<String>,
    pub notes: Option<String>,
    pub items: Vec<CreateStockTransferItemRequest>,
}

#[derive(serde::Deserialize)]
pub struct ShipStockTransferItemRequest {
    pub product_id: uuid::Uuid,
    pub qty_sent: bigdecimal::BigDecimal,
    pub notes: Option<String>,
}

#[derive(serde::Deserialize)]
pub struct ShipStockTransferRequest {
    pub driver_name: Option<String>,
    pub vehicle_number: Option<String>,
    pub notes: Option<String>,
    pub user_id: Option<uuid::Uuid>,
    pub items: Option<Vec<ShipStockTransferItemRequest>>,
}

#[derive(serde::Deserialize)]
pub struct ReceiveStockTransferItemRequest {
    pub product_id: uuid::Uuid,
    pub qty_received: bigdecimal::BigDecimal,
    pub qty_damaged: Option<bigdecimal::BigDecimal>,
    pub notes: Option<String>,
}

#[derive(serde::Deserialize)]
pub struct ReceiveStockTransferRequest {
    pub user_id: Option<uuid::Uuid>,
    pub items: Vec<ReceiveStockTransferItemRequest>,
}

#[derive(serde::Serialize)]
pub struct StockTransferItemResponse {
    pub id: uuid::Uuid,
    pub product_id: uuid::Uuid,
    pub product_name: String,
    pub uom_id: uuid::Uuid,
    pub uom_code: String,
    pub qty_requested: bigdecimal::BigDecimal,
    pub qty_sent: bigdecimal::BigDecimal,
    pub qty_received: bigdecimal::BigDecimal,
    pub qty_damaged: bigdecimal::BigDecimal,
    pub qty_lost: bigdecimal::BigDecimal,
    pub qty_over: bigdecimal::BigDecimal,
    pub notes: Option<String>,
}

#[derive(serde::Serialize)]
pub struct StockTransferResponse {
    pub id: uuid::Uuid,
    pub transfer_number: String,
    pub from_warehouse_id: uuid::Uuid,
    pub to_warehouse_id: uuid::Uuid,
    pub transfer_date: jiff::Timestamp,
    pub transfer_type: String,
    pub status: String,
    pub driver_name: Option<String>,
    pub vehicle_number: Option<String>,
    pub notes: Option<String>,
    pub shipped_at: Option<jiff::Timestamp>,
    pub received_at: Option<jiff::Timestamp>,
    pub items: Vec<StockTransferItemResponse>,
}

impl From<&crate::domain::stock_transfer::StockTransfer> for StockTransferResponse {
    fn from(t: &crate::domain::stock_transfer::StockTransfer) -> Self {
        Self {
            id: t.id,
            transfer_number: t.transfer_number.clone(),
            from_warehouse_id: t.from_warehouse_id,
            to_warehouse_id: t.to_warehouse_id,
            transfer_date: t.transfer_date,
            transfer_type: t.transfer_type.clone(),
            status: t.status.clone(),
            driver_name: t.driver_name.clone(),
            vehicle_number: t.vehicle_number.clone(),
            notes: t.notes.clone(),
            shipped_at: t.shipped_at,
            received_at: t.received_at,
            items: t
                .items
                .iter()
                .map(|i| StockTransferItemResponse {
                    id: i.id,
                    product_id: i.product_id,
                    product_name: i.product_name.clone(),
                    uom_id: i.uom_id,
                    uom_code: i.uom_code.clone(),
                    qty_requested: i.qty_requested.clone(),
                    qty_sent: i.qty_sent.clone(),
                    qty_received: i.qty_received.clone(),
                    qty_damaged: i.qty_damaged.clone(),
                    qty_lost: i.qty_lost.clone(),
                    qty_over: i.qty_over.clone(),
                    notes: i.notes.clone(),
                })
                .collect(),
        }
    }
}
