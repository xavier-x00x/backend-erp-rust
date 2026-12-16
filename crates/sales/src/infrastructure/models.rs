use sqlx::FromRow;
use time::{Date, PrimitiveDateTime};

#[derive(Debug, FromRow)]
pub struct CustomerRow {
    pub id: String,
    pub code: String,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub tax_id: Option<String>,
    pub is_active: bool,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct PosRegisterRow {
    pub id: String,
    pub name: String,
    pub code: String,
    pub status: String,
    pub starting_cash: bigdecimal::BigDecimal,
    pub warehouse_id: String,
    pub store_id: Option<String>,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct PosSessionRow {
    pub id: String,
    pub pos_register_id: String,
    pub warehouse_id: String,
    pub store_id: Option<String>,
    pub user_id: String,
    pub start_time: PrimitiveDateTime,
    pub end_time: Option<PrimitiveDateTime>,
    pub start_cash: bigdecimal::BigDecimal,
    pub expected_cash: bigdecimal::BigDecimal,
    pub end_cash: Option<bigdecimal::BigDecimal>,
    pub cash_difference: Option<bigdecimal::BigDecimal>,
    pub status: String,
    pub z_report_generated: bool,
    pub created_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct PosInvoiceRow {
    pub id: String,
    pub pos_session_id: String,
    pub store_id: Option<String>,
    pub customer_id: Option<String>,
    pub server_user_id: Option<String>,
    pub subtotal: bigdecimal::BigDecimal,
    pub discount_amount: bigdecimal::BigDecimal,
    pub tax_amount: bigdecimal::BigDecimal,
    pub total_amount: bigdecimal::BigDecimal,
    pub payment_method: Option<String>,
    pub status: String,
    pub is_z_closed: bool,
    pub voided_by_id: Option<String>,
    pub void_reason: Option<String>,
    pub voided_at: Option<PrimitiveDateTime>,
    pub created_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct PosReturnRow {
    pub id: String,
    pub pos_session_id: String,
    pub store_id: Option<String>,
    pub customer_id: Option<String>,
    pub pos_invoice_id: Option<String>,
    pub reason: Option<String>,
    pub total_amount: bigdecimal::BigDecimal,
    pub status: String,
    pub created_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct PosReturnItemRow {
    pub id: String,
    pub pos_return_id: String,
    pub product_id: String,
    pub quantity: bigdecimal::BigDecimal,
    pub refund_amount: bigdecimal::BigDecimal,
}

#[derive(Debug, FromRow)]
pub struct PromotionRow {
    pub id: String,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub store_id: Option<String>,
    pub r#type: String,
    pub value: bigdecimal::BigDecimal,
    pub start_date: PrimitiveDateTime,
    pub end_date: PrimitiveDateTime,
    pub is_active: bool,
    pub usage_limit: Option<i32>,
    pub times_used: i32,
    pub priority: i32,
    pub is_stackable: bool,
    pub apply_multiple: bool,
    pub max_applications: Option<i32>,
    pub limit_per_customer: Option<i32>,
    pub limit_reset_period: Option<String>,
    pub sponsor_supplier_id: Option<String>,
    pub supplier_funding_pct: bigdecimal::BigDecimal,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct PosInvoiceItemRow {
    pub id: String,
    pub pos_invoice_id: String,
    pub product_id: String,
    pub quantity: bigdecimal::BigDecimal,
    pub unit_price: bigdecimal::BigDecimal,
    pub total_price: bigdecimal::BigDecimal,
}

#[derive(Debug, FromRow)]
pub struct PromotionConditionRow {
    pub id: String,
    pub promotion_id: String,
    pub condition_type: String,
    pub target_type: String,
    pub target_id: Option<String>,
    pub required_value: bigdecimal::BigDecimal,
}

#[derive(Debug, FromRow)]
pub struct PromotionRewardRow {
    pub id: String,
    pub promotion_id: String,
    pub reward_type: String,
    pub target_type: String,
    pub target_id: Option<String>,
    pub reward_value: bigdecimal::BigDecimal,
    pub max_discount_amount: Option<bigdecimal::BigDecimal>,
    pub limit_per_customer: Option<i32>,
}

#[derive(Debug, FromRow)]
pub struct PromotionTargetItemRow {
    pub id: String,
    pub promotion_id: String,
    pub product_id: String,
    pub is_condition: bool,
}

#[derive(Debug, FromRow)]
pub struct PromotionUsageLogRow {
    pub id: String,
    pub promotion_id: String,
    pub customer_id: Option<String>,
    pub product_id: Option<String>,
    pub usage_date: Date,
    pub qty_used: bigdecimal::BigDecimal,
}

#[derive(Debug, FromRow)]
pub struct SalesItemPromotionRow {
    pub id: String,
    pub pos_invoice_item_id: String,
    pub promotion_id: String,
    pub discount_amount: bigdecimal::BigDecimal,
    pub store_burden: bigdecimal::BigDecimal,
    pub supplier_burden: bigdecimal::BigDecimal,
}

#[derive(Debug, FromRow)]
pub struct PointExclusionRow {
    pub id: String,
    pub store_id: Option<String>,
    pub store_name: Option<String>,
    pub target_type: String,
    pub target_id: String,
    pub target_name: Option<String>,
    pub reason: Option<String>,
    pub is_active: bool,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}
