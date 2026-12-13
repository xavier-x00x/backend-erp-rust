//! Struct `FromRow` yang memetakan tabel MySQL apa adanya.
//!
//! Tipe di sini bukan tipe domain: UUID tetap `String` (`CHAR(36)`) dan waktu
//! tetap `time::PrimitiveDateTime`. Konversinya ada di `mapper.rs`.

use bigdecimal::BigDecimal;
use time::PrimitiveDateTime;

/// Satu baris tabel `brands`.
#[derive(Debug, sqlx::FromRow)]
pub struct BrandRow {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

/// Satu baris tabel `categories`.
#[derive(Debug, sqlx::FromRow)]
pub struct CategoryRow {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub parent_id: Option<String>,
    pub is_active: bool,
    pub sort_order: i32,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

/// Satu baris tabel `uoms`.
#[derive(Debug, sqlx::FromRow)]
pub struct UomRow {
    pub id: String,
    pub code: String,
    pub name: String,
    pub abbreviation: Option<String>,
    pub is_active: bool,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

/// Satu baris tabel `taxes`.
#[derive(Debug, sqlx::FromRow)]
pub struct TaxRow {
    pub id: String,
    pub code: String,
    pub name: String,
    pub rate: bigdecimal::BigDecimal,
    pub is_active: bool,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

/// Satu baris tabel `price_lists`.
#[derive(Debug, sqlx::FromRow)]
pub struct PriceListRow {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub starts_at: Option<PrimitiveDateTime>,
    pub ends_at: Option<PrimitiveDateTime>,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

/// Satu baris tabel `price_list_items`.
#[derive(Debug, sqlx::FromRow)]
pub struct PriceListItemRow {
    pub id: String,
    pub price_list_id: String,
    pub product_id: String,
    pub price: bigdecimal::BigDecimal,
    pub valid_from: Option<PrimitiveDateTime>,
    pub valid_until: Option<PrimitiveDateTime>,
    pub created_at: PrimitiveDateTime,
}

/// Satu baris tabel `product_compositions`.
#[derive(Debug, sqlx::FromRow)]
pub struct ProductCompositionRow {
    pub id: String,
    pub parent_product_id: String,
    pub component_product_id: String,
    pub quantity: BigDecimal,
    pub scrap_percentage: BigDecimal,
    pub uom_id: String,
    pub work_center_id: Option<String>,
    pub deleted_at: Option<PrimitiveDateTime>,
    pub created_at: PrimitiveDateTime,
}

/// Satu baris tabel `product_prices`.
#[derive(Debug, sqlx::FromRow)]
pub struct ProductPriceRow {
    pub id: String,
    pub price_list_id: String,
    pub product_id: String,
    pub uom_id: String,
    pub markup_pct: BigDecimal,
    pub sell_price: BigDecimal,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

/// Satu baris tabel `product_uom_conversions`.
#[derive(Debug, sqlx::FromRow)]
pub struct ProductUomConversionRow {
    pub id: String,
    pub product_id: String,
    pub uom_id: String,
    pub conversion_rate: BigDecimal,
    pub barcode: Option<String>,
    pub length: BigDecimal,
    pub width: BigDecimal,
    pub height: BigDecimal,
    pub weight: BigDecimal,
    pub is_stackable: bool,
    pub max_stack_layer: i32,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

/// Satu baris tabel `products`.
#[derive(Debug, sqlx::FromRow)]
pub struct ProductRow {
    pub id: String,
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    pub category_id: Option<String>,
    pub brand_id: Option<String>,
    pub price: bigdecimal::BigDecimal,
    pub cost_price: Option<bigdecimal::BigDecimal>,
    pub stock_quantity: i32,
    pub is_active: bool,
    pub is_tracked: bool,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}
