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
