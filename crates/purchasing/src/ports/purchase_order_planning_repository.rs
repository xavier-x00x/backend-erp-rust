use crate::domain::purchase_order_planning::PurchaseOrderPlanning;
use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

/// Parameter perhitungan untuk satu hubungan produk-supplier.
#[derive(Debug, Clone)]
pub struct PlanningCandidate {
    pub product_supplier_id: Uuid,
    pub product_id: Uuid,
    pub supplier_id: Uuid,
    pub lead_time_days: i32,
    pub average_daily_sales: BigDecimal,
    pub safety_stock_quantity: BigDecimal,
    pub max_stock_quantity: BigDecimal,
}

#[async_trait::async_trait]
pub trait PurchaseOrderPlanningRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PurchaseOrderPlanning>, AppError>;

    async fn list(
        &self,
        store_id: Option<Uuid>,
        status: Option<&str>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<PurchaseOrderPlanning>, AppError>;

    async fn create(&self, planning: &PurchaseOrderPlanning) -> Result<(), AppError>;
    async fn update(&self, planning: &PurchaseOrderPlanning) -> Result<(), AppError>;

    /// Hubungan produk-supplier aktif beserta parameter perencanaannya.
    async fn candidates(&self) -> Result<Vec<PlanningCandidate>, AppError>;
}
