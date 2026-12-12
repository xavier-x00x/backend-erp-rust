use bigdecimal::BigDecimal;
use jiff::Timestamp;
use uuid::Uuid;

pub const STATUS_PENDING: &str = "PENDING";
pub const STATUS_APPROVED: &str = "APPROVED";
pub const STATUS_IGNORED: &str = "IGNORED";

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ProductionPlan {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub work_center_id: Uuid,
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
    pub recommended_produce_qty: BigDecimal,
    pub produce_qty: BigDecimal,

    pub is_selected: bool,
    pub calculated_date: Timestamp,
    pub status: String,
    pub processed_by: Option<Uuid>,
    pub processed_at: Option<Timestamp>,
    pub production_batch_id: Option<Uuid>,

    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone)]
pub struct ProductionPlanningData {
    pub warehouse_id: Uuid,
    pub work_center_id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub uom_id: Uuid,
    pub uom_code: String,
    pub default_lead_time_days: i32,
    pub average_daily_sales: BigDecimal,
    pub safety_stock_qty: BigDecimal,
    pub max_stock_qty: BigDecimal,
    pub current_stock: BigDecimal,
    pub pending_transfer_demand: BigDecimal,
}

impl ProductionPlan {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        warehouse_id: Uuid,
        work_center_id: Uuid,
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
        recommended_produce_qty: BigDecimal,
        calculated_date: Timestamp,
    ) -> Result<Self, ProductionPlanError> {
        if current_stock < 0 {
            return Err(ProductionPlanError::StokNegatif);
        }
        if recommended_produce_qty < 0 {
            return Err(ProductionPlanError::JumlahNegatif);
        }
        if lead_time_days < 0 {
            return Err(ProductionPlanError::LeadTimeNegatif);
        }

        let now = Timestamp::now();
        Ok(Self {
            id: Uuid::now_v7(),
            warehouse_id,
            work_center_id,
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
            recommended_produce_qty: recommended_produce_qty.clone(),
            produce_qty: recommended_produce_qty,
            is_selected: true,
            calculated_date,
            status: STATUS_PENDING.to_string(),
            processed_by: None,
            processed_at: None,
            production_batch_id: None,
            created_at: now,
            updated_at: now,
        })
    }

    pub fn set_produce_qty(&mut self, produce_qty: BigDecimal) -> Result<(), ProductionPlanError> {
        if self.status != STATUS_PENDING {
            return Err(ProductionPlanError::SudahDiproses);
        }
        if produce_qty < 0 {
            return Err(ProductionPlanError::JumlahNegatif);
        }
        self.produce_qty = produce_qty;
        self.updated_at = Timestamp::now();
        Ok(())
    }

    pub fn approve(
        &mut self,
        user_id: Option<Uuid>,
        production_batch_id: Uuid,
        at: Timestamp,
    ) -> Result<(), ProductionPlanError> {
        if self.status != STATUS_PENDING {
            return Err(ProductionPlanError::SudahDiproses);
        }
        self.status = STATUS_APPROVED.to_string();
        self.processed_by = user_id;
        self.processed_at = Some(at);
        self.production_batch_id = Some(production_batch_id);
        self.updated_at = at;
        Ok(())
    }

    pub fn ignore(
        &mut self,
        user_id: Option<Uuid>,
        at: Timestamp,
    ) -> Result<(), ProductionPlanError> {
        if self.status != STATUS_PENDING {
            return Err(ProductionPlanError::SudahDiproses);
        }
        self.status = STATUS_IGNORED.to_string();
        self.processed_by = user_id;
        self.processed_at = Some(at);
        self.updated_at = at;
        Ok(())
    }
}

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum ProductionPlanError {
    #[error("stok tidak boleh negatif")]
    StokNegatif,
    #[error("jumlah tidak boleh negatif")]
    JumlahNegatif,
    #[error("lead time tidak boleh negatif")]
    LeadTimeNegatif,
    #[error("perencanaan sudah diproses")]
    SudahDiproses,
}
