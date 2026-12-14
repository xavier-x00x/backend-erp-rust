use crate::domain::purchase_invoice::PurchaseInvoice;
use jiff::civil::Date;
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

    /// Tulis pembayaran (penuh atau sebagian) dan jurnal kas dalam satu transaksi.
    ///
    /// `amount` adalah kas yang dibayar; `settled_ids` adalah beban promo
    /// supplier yang diakui saat pembayaran.
    async fn pay(
        &self,
        uow: &mut shared::uow::UnitOfWork<'_>,
        invoice: &PurchaseInvoice,
        amount: &bigdecimal::BigDecimal,
        settled_ids: &[Uuid],
    ) -> Result<(), AppError>;

    /// Alokasikan pembayaran ke beberapa tagihan dalam satu transaksi.
    async fn allocate(
        &self,
        uow: &mut shared::uow::UnitOfWork<'_>,
        allocations: &[(PurchaseInvoice, bigdecimal::BigDecimal)],
    ) -> Result<(), AppError>;

    /// Total hutang belum dibayar per bucket umur, per tanggal as_of.
    async fn aging(&self, as_of: Date) -> Result<Vec<(String, bigdecimal::BigDecimal)>, AppError>;

    /// Pastikan tagihan cocok dengan pesanan dan penerimaan sebelum dibayar.
    async fn ensure_three_way_match(&self, invoice: &PurchaseInvoice) -> Result<(), AppError>;

    /// Daftar beban promo supplier yang belum diselesaikan, beserta nominalnya.
    async fn unsettled_supplier_promotion_burdens(
        &self,
        supplier_id: Uuid,
    ) -> Result<Vec<(Uuid, bigdecimal::BigDecimal)>, AppError>;
}
