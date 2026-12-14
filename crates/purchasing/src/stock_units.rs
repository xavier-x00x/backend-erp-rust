//! Konversi kuantitas pecahan ke satuan stok lama.
//!
//! Perintah stok inventory masih memakai `i32`. Kuantitas pecahan dibulatkan
//! setengah ke atas sampai kolom agregat `products.stock_quantity` juga
//! dimigrasikan.

use bigdecimal::{BigDecimal, RoundingMode, ToPrimitive};
use shared::error::AppError;

/// Bulatkan kuantitas ke satuan terkecil, setengah ke atas.
pub fn to_stock_units(value: &BigDecimal) -> Result<i32, AppError> {
    value
        .with_scale_round(0, RoundingMode::HalfUp)
        .to_i32()
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("kuantitas terlalu besar")))
}
