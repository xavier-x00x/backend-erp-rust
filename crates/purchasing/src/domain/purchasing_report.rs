use bigdecimal::BigDecimal;
use jiff::civil::Date;
use uuid::Uuid;

/// Ringkasan pembelian per supplier.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct PurchaseSummaryItem {
    pub supplier_id: Uuid,
    pub supplier_code: String,
    pub supplier_name: String,
    pub total_invoices: i64,
    pub total_amount: BigDecimal,
    pub total_paid: BigDecimal,
    pub total_remaining: BigDecimal,
}

/// Laporan ringkasan pembelian dalam satu rentang tanggal.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct PurchasingSummary {
    pub start_date: Date,
    pub end_date: Date,
    pub total_invoices: i64,
    pub total_amount: BigDecimal,
    pub total_paid: BigDecimal,
    pub total_remaining: BigDecimal,
    pub items: Vec<PurchaseSummaryItem>,
}

/// Pembelian per produk.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ProductPurchaseItem {
    pub product_id: Uuid,
    pub total_quantity: BigDecimal,
    pub total_value: BigDecimal,
    pub average_unit_price: BigDecimal,
}

/// Laporan analisis pembelian per produk.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ProductPurchaseAnalysis {
    pub start_date: Date,
    pub end_date: Date,
    pub total_products: i64,
    pub total_quantity: BigDecimal,
    pub total_value: BigDecimal,
    pub items: Vec<ProductPurchaseItem>,
}

/// Satu baris PO yang belum diterima penuh.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct UnfulfilledOrderItem {
    pub purchase_order_id: Uuid,
    pub reference_number: String,
    pub supplier_id: Uuid,
    pub status: String,
    pub expected_delivery: Option<Date>,
    pub product_id: Uuid,
    pub quantity_ordered: BigDecimal,
    pub quantity_received: BigDecimal,
    pub quantity_remaining: BigDecimal,
    pub unit_price: BigDecimal,
    pub outstanding_amount: BigDecimal,
}

/// Laporan PO yang belum terealisasi penuh.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct UnfulfilledOrders {
    pub start_date: Date,
    pub end_date: Date,
    pub total_orders: i64,
    pub total_ordered_value: BigDecimal,
    pub total_received_value: BigDecimal,
    pub total_unfulfilled_value: BigDecimal,
    pub items: Vec<UnfulfilledOrderItem>,
}
