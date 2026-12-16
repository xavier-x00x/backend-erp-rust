use sqlx::FromRow;
use time::PrimitiveDateTime;

#[derive(Debug, FromRow)]
pub struct SupplierCategoryRow {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct SupplierRow {
    pub id: String,
    pub code: String,
    pub name: String,
    pub contact_person: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub is_active: bool,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct PurchaseOrderRow {
    pub id: String,
    pub supplier_id: String,
    pub reference_number: String,
    pub status: String,
    pub total_amount: bigdecimal::BigDecimal,
    pub tax_amount: bigdecimal::BigDecimal,
    pub discount_amount: bigdecimal::BigDecimal,
    pub notes: Option<String>,
    pub created_by: Option<String>,
    pub expected_delivery: Option<time::Date>,
    pub warehouse_id: Option<String>,
    pub notification_method: String,
    pub notification_status: String,
    pub sent_at: Option<PrimitiveDateTime>,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct PurchaseOrderItemRow {
    pub id: String,
    pub purchase_order_id: String,
    pub product_id: String,
    pub quantity: bigdecimal::BigDecimal,
    pub unit_price: bigdecimal::BigDecimal,
    pub discount_percent: bigdecimal::BigDecimal,
    pub tax_rate: bigdecimal::BigDecimal,
    pub total_price: bigdecimal::BigDecimal,
    pub received_quantity: bigdecimal::BigDecimal,
}

#[derive(Debug, FromRow)]
pub struct GoodsReceiptRow {
    pub id: String,
    pub purchase_order_id: Option<String>,
    pub supplier_id: Option<String>,
    pub reference_number: String,
    pub warehouse_id: String,
    pub received_by: Option<String>,
    pub status: String,
    pub is_over_received_override: bool,
    pub override_approved_by_id: Option<String>,
    pub notes: Option<String>,
    pub received_at: Option<PrimitiveDateTime>,
    pub created_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct GoodsReceiptItemRow {
    pub id: String,
    pub goods_receipt_id: String,
    pub purchase_order_item_id: Option<String>,
    pub product_id: String,
    pub quantity: bigdecimal::BigDecimal,
    pub rejected_quantity: bigdecimal::BigDecimal,
    pub unit_price: bigdecimal::BigDecimal,
    pub total_price: bigdecimal::BigDecimal,
    pub reject_reason: Option<String>,
}

#[derive(Debug, FromRow)]
pub struct PurchaseInvoiceRow {
    pub id: String,
    pub purchase_order_id: Option<String>,
    pub supplier_id: String,
    pub invoice_number: String,
    pub issue_date: time::Date,
    pub due_date: Option<time::Date>,
    pub status: String,
    pub total_amount: bigdecimal::BigDecimal,
    pub tax_amount: bigdecimal::BigDecimal,
    pub paid_amount: bigdecimal::BigDecimal,
    pub notes: Option<String>,
    pub created_by: Option<String>,
    pub paid_at: Option<PrimitiveDateTime>,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct PurchaseInvoiceItemRow {
    pub id: String,
    pub purchase_invoice_id: String,
    pub product_id: String,
    pub quantity: bigdecimal::BigDecimal,
    pub unit_price: bigdecimal::BigDecimal,
    pub total_price: bigdecimal::BigDecimal,
}

#[derive(Debug, FromRow)]
pub struct ProductSupplierRow {
    pub id: String,
    pub product_id: String,
    pub supplier_id: String,
    pub lead_time_days: i32,
    pub min_order_quantity: bigdecimal::BigDecimal,
    pub average_daily_sales: bigdecimal::BigDecimal,
    pub safety_stock_quantity: bigdecimal::BigDecimal,
    pub max_stock_quantity: bigdecimal::BigDecimal,
    pub preferred_price: Option<bigdecimal::BigDecimal>,
    pub is_active: bool,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct PurchaseReturnRow {
    pub id: String,
    pub return_number: String,
    pub return_date: time::Date,
    pub purchase_invoice_id: String,
    pub supplier_id: String,
    pub warehouse_id: String,
    pub status: String,
    pub subtotal: bigdecimal::BigDecimal,
    pub tax_amount: bigdecimal::BigDecimal,
    pub total_amount: bigdecimal::BigDecimal,
    pub notes: Option<String>,
    pub created_by: Option<String>,
    pub posted_by: Option<String>,
    pub posted_at: Option<PrimitiveDateTime>,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct PurchaseReturnItemRow {
    pub id: String,
    pub purchase_return_id: String,
    pub product_id: String,
    pub quantity: bigdecimal::BigDecimal,
    pub unit_price: bigdecimal::BigDecimal,
    pub total_price: bigdecimal::BigDecimal,
}

#[derive(Debug, FromRow)]
pub struct PurchaseOrderPlanningRow {
    pub id: String,
    pub store_id: Option<String>,
    pub product_id: String,
    pub product_supplier_id: String,
    pub supplier_id: String,
    pub current_stock: bigdecimal::BigDecimal,
    pub safety_stock: bigdecimal::BigDecimal,
    pub reorder_point: bigdecimal::BigDecimal,
    pub average_daily_sales: bigdecimal::BigDecimal,
    pub lead_time_days: i32,
    pub recommended_order_qty: bigdecimal::BigDecimal,
    pub order_qty: bigdecimal::BigDecimal,
    pub status: String,
    pub processed_by: Option<String>,
    pub processed_at: Option<PrimitiveDateTime>,
    pub purchase_order_id: Option<String>,
    pub calculated_date: PrimitiveDateTime,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

/// Parameter perhitungan perencanaan: satu baris per hubungan produk-supplier.
#[derive(Debug, FromRow)]
pub struct PlanningCandidateRow {
    pub product_supplier_id: String,
    pub product_id: String,
    pub supplier_id: String,
    pub lead_time_days: i32,
    pub average_daily_sales: bigdecimal::BigDecimal,
    pub safety_stock_quantity: bigdecimal::BigDecimal,
    pub max_stock_quantity: bigdecimal::BigDecimal,
}
