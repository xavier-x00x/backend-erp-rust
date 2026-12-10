use crate::domain::purchasing_report::{
    ProductPurchaseAnalysis, PurchasingSummary, UnfulfilledOrders,
};
use jiff::civil::Date;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait PurchasingReportRepository: Send + Sync {
    /// Ringkasan pembelian per supplier pada rentang tanggal tagihan.
    async fn summary(
        &self,
        start_date: Date,
        end_date: Date,
        supplier_id: Option<Uuid>,
    ) -> Result<PurchasingSummary, AppError>;

    /// Pembelian per produk pada rentang tanggal tagihan.
    async fn product_analysis(
        &self,
        start_date: Date,
        end_date: Date,
        supplier_id: Option<Uuid>,
    ) -> Result<ProductPurchaseAnalysis, AppError>;

    /// PO yang jumlahnya belum diterima penuh.
    async fn unfulfilled_orders(
        &self,
        start_date: Date,
        end_date: Date,
        supplier_id: Option<Uuid>,
    ) -> Result<UnfulfilledOrders, AppError>;
}
