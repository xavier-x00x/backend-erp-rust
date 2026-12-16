use crate::domain::purchase_order::PurchaseOrder;
use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

/// Satu baris PO untuk data laporan PDF notifikasi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchaseOrderNotificationItem {
    pub product_name: String,
    pub quantity: BigDecimal,
    pub unit_price: BigDecimal,
    pub total_price: BigDecimal,
}

/// Data PO lengkap untuk merakit PDF dan mengirim notifikasi ke supplier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchaseOrderNotificationData {
    pub order: PurchaseOrder,
    pub supplier_name: String,
    pub supplier_address: Option<String>,
    pub supplier_phone: Option<String>,
    pub supplier_email: Option<String>,
    pub approved_by_name: Option<String>,
    pub items: Vec<PurchaseOrderNotificationItem>,
}

#[async_trait::async_trait]
pub trait PurchaseOrderRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PurchaseOrder>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<PurchaseOrder>, AppError>;
    async fn create(&self, order: &PurchaseOrder) -> Result<(), AppError>;

    /// Setujui PO yang masih draft.
    async fn approve(&self, order: &PurchaseOrder) -> Result<(), AppError>;

    /// Data PO beserta supplier, approver, dan nama produk untuk notifikasi.
    async fn find_notification_data(
        &self,
        id: Uuid,
    ) -> Result<Option<PurchaseOrderNotificationData>, AppError>;

    /// Simpan status notifikasi dan waktu kirim PO.
    async fn update_notification(&self, order: &PurchaseOrder) -> Result<(), AppError>;
}
