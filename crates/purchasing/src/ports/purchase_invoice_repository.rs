use crate::domain::purchase_invoice::PurchaseInvoice;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait PurchaseInvoiceRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PurchaseInvoice>, AppError>;
    async fn list(
        &self,
        purchase_order_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<PurchaseInvoice>, AppError>;
    async fn create(&self, invoice: &PurchaseInvoice) -> Result<(), AppError>;

    /// Tulis pembayaran penuh dan jurnal kas dalam satu transaksi.
    async fn pay(&self, invoice: &PurchaseInvoice) -> Result<(), AppError>;
}
