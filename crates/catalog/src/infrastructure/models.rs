//! Struct `FromRow` yang memetakan tabel MySQL apa adanya.
//!
//! Tipe di sini bukan tipe domain: UUID tetap `String` (`CHAR(36)`) dan waktu
//! tetap `time::PrimitiveDateTime`. Konversinya ada di `mapper.rs`.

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
