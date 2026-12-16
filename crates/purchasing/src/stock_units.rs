//! Konversi kuantitas pecahan ke satuan stok bulat.
//!
//! Kuantitas stok sekarang disimpan sebagai `DECIMAL(15,3)` di
//! `inventory_stocks`. Fungsi ini hanya membulatkan ke bilangan bulat bila ada
//! pemanggil lama yang masih membutuhkannya.

use bigdecimal::{BigDecimal, RoundingMode, ToPrimitive};
use shared::error::AppError;

/// Bulatkan kuantitas ke satuan terkecil, setengah ke atas.
pub fn to_stock_units(value: &BigDecimal) -> Result<i32, AppError> {
    value
        .with_scale_round(0, RoundingMode::HalfUp)
        .to_i32()
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("kuantitas terlalu besar")))
}
