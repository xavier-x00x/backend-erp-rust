use bigdecimal::BigDecimal;
use jiff::Timestamp;
use uuid::Uuid;

pub const STP_STATUS_PENDING: &str = "PENDING";
pub const STP_STATUS_APPROVED: &str = "APPROVED";
pub const STP_STATUS_IGNORED: &str = "IGNORED";

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct StockTransferPlanning {
    pub id: Uuid,
    pub store_id: Uuid,
    pub destination_warehouse_id: Uuid,
    pub source_warehouse_id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub uom_id: Uuid,
    pub uom_code: String,

    pub current_stock: BigDecimal,
    pub safety_stock: BigDecimal,
    pub dynamic_safety_stock: BigDecimal,
    pub max_stock_qty: BigDecimal,
    pub reorder_point: BigDecimal,
    pub average_daily_sales: BigDecimal,
    pub lead_time_days: i32,
    pub lead_time_demand: BigDecimal,
    pub dc_available_stock: BigDecimal,
    pub dc_deficit_qty: BigDecimal,
    pub has_bom: bool,
    pub recommended_transfer_qty: BigDecimal,
    pub transfer_qty: BigDecimal,

    pub is_selected: bool,
    pub calculated_date: Timestamp,
    pub status: String,
    pub processed_by: Option<Uuid>,
    pub processed_at: Option<Timestamp>,
    pub stock_transfer_id: Option<Uuid>,
    pub production_plan_id: Option<Uuid>,

    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone)]
pub struct StockTransferPlanningData {
    pub store_id: Uuid,
    pub destination_warehouse_id: Uuid,
    pub source_warehouse_id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub uom_id: Uuid,
    pub uom_code: String,
    pub default_lead_time_days: i32,
    pub average_daily_sales: BigDecimal,
    pub safety_stock_qty: BigDecimal,
    pub max_stock_qty: BigDecimal,
    pub current_stock: BigDecimal,
    pub dc_available_stock: BigDecimal,
    pub has_bom: bool,
}

impl StockTransferPlanning {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        store_id: Uuid,
        destination_warehouse_id: Uuid,
        source_warehouse_id: Uuid,
        product_id: Uuid,
        product_name: String,
        uom_id: Uuid,
        uom_code: String,
        current_stock: BigDecimal,
        safety_stock: BigDecimal,
        dynamic_safety_stock: BigDecimal,
        max_stock_qty: BigDecimal,
        reorder_point: BigDecimal,
        average_daily_sales: BigDecimal,
        lead_time_days: i32,
        lead_time_demand: BigDecimal,
        dc_available_stock: BigDecimal,
        dc_deficit_qty: BigDecimal,
        has_bom: bool,
        recommended_transfer_qty: BigDecimal,
        calculated_date: Timestamp,
    ) -> Result<Self, StockTransferPlanningError> {
        let now = Timestamp::now();
        Ok(Self {
            id: Uuid::now_v7(),
            store_id,
            destination_warehouse_id,
            source_warehouse_id,
            product_id,
            product_name,
            uom_id,
            uom_code,
            current_stock,
            safety_stock,
            dynamic_safety_stock,
            max_stock_qty,
            reorder_point,
            average_daily_sales,
            lead_time_days,
            lead_time_demand,
            dc_available_stock,
            dc_deficit_qty,
            has_bom,
            recommended_transfer_qty: recommended_transfer_qty.clone(),
            transfer_qty: recommended_transfer_qty,
            is_selected: true,
            calculated_date,
            status: STP_STATUS_PENDING.to_string(),
            processed_by: None,
            processed_at: None,
            stock_transfer_id: None,
            production_plan_id: None,
            created_at: now,
            updated_at: now,
        })
    }

    pub fn set_transfer_qty(&mut self, qty: BigDecimal) -> Result<(), StockTransferPlanningError> {
        if self.status != STP_STATUS_PENDING {
            return Err(StockTransferPlanningError::SudahDiproses);
        }
        if qty < 0 {
            return Err(StockTransferPlanningError::JumlahNegatif);
        }
        self.transfer_qty = qty;
        self.updated_at = Timestamp::now();
        Ok(())
    }

    pub fn approve(
        &mut self,
        user_id: Option<Uuid>,
        stock_transfer_id: Uuid,
        at: Timestamp,
    ) -> Result<(), StockTransferPlanningError> {
        if self.status != STP_STATUS_PENDING {
            return Err(StockTransferPlanningError::SudahDiproses);
        }
        self.status = STP_STATUS_APPROVED.to_string();
        self.processed_by = user_id;
        self.processed_at = Some(at);
        self.stock_transfer_id = Some(stock_transfer_id);
        self.updated_at = at;
        Ok(())
    }

    pub fn ignore(
        &mut self,
        user_id: Option<Uuid>,
        at: Timestamp,
    ) -> Result<(), StockTransferPlanningError> {
        if self.status != STP_STATUS_PENDING {
            return Err(StockTransferPlanningError::SudahDiproses);
        }
        self.status = STP_STATUS_IGNORED.to_string();
        self.processed_by = user_id;
        self.processed_at = Some(at);
        self.updated_at = at;
        Ok(())
    }
}

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum StockTransferPlanningError {
    #[error("jumlah tidak boleh negatif")]
    JumlahNegatif,
    #[error("perencanaan sudah diproses")]
    SudahDiproses,
}
