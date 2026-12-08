//! Entity `Product` dan aturan bisnisnya.

use bigdecimal::BigDecimal;
use jiff::Timestamp;
use uuid::Uuid;

/// Panjang maksimum SKU, sama dengan kolom `products.sku VARCHAR(100)`.
pub const MAX_SKU_LEN: usize = 100;

/// Panjang maksimum nama produk.
pub const MAX_NAME_LEN: usize = 255;

/// Produk. `is_active = false` berarti dinonaktifkan, bukan dihapus.
#[derive(Debug, Clone, PartialEq)]
pub struct Product {
    pub id: Uuid,
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    pub category_id: Option<Uuid>,
    pub brand_id: Option<Uuid>,
    pub price: BigDecimal,
    pub cost_price: Option<BigDecimal>,
    pub stock_quantity: i32,
    pub is_active: bool,
    pub is_tracked: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Product {
    /// Membuat produk baru yang langsung aktif.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        sku: impl Into<String>,
        name: impl Into<String>,
        description: Option<String>,
        category_id: Option<Uuid>,
        brand_id: Option<Uuid>,
        price: BigDecimal,
        cost_price: Option<BigDecimal>,
        stock_quantity: i32,
        is_tracked: bool,
    ) -> Result<Self, ProductError> {
        let sku = sku.into().trim().to_string();
        if sku.is_empty() {
            return Err(ProductError::EmptySku);
        }
        if sku.chars().count() > MAX_SKU_LEN {
            return Err(ProductError::SkuTooLong);
        }

        let name = name.into().trim().to_string();
        if name.is_empty() {
            return Err(ProductError::EmptyName);
        }
        if name.chars().count() > MAX_NAME_LEN {
            return Err(ProductError::NameTooLong);
        }

        if price < 0 {
            return Err(ProductError::NegativePrice);
        }

        if let Some(cost) = &cost_price
            && *cost < 0
        {
            return Err(ProductError::NegativeCostPrice);
        }

        if stock_quantity < 0 {
            return Err(ProductError::NegativeStock);
        }

        let description = description
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        let now = Timestamp::now();

        Ok(Self {
            id: Uuid::now_v7(),
            sku,
            name,
            description,
            category_id,
            brand_id,
            price,
            cost_price,
            stock_quantity,
            is_active: true,
            is_tracked,
            created_at: now,
            updated_at: now,
        })
    }

    /// Menonaktifkan produk tanpa menghapus barisnya.
    pub fn deactivate(&mut self) {
        self.is_active = false;
        self.updated_at = Timestamp::now();
    }

    /// Memperbarui data produk.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        sku: impl Into<String>,
        name: impl Into<String>,
        description: Option<String>,
        category_id: Option<Uuid>,
        brand_id: Option<Uuid>,
        price: BigDecimal,
        cost_price: Option<BigDecimal>,
        stock_quantity: i32,
        is_tracked: bool,
        is_active: bool,
    ) -> Result<(), ProductError> {
        let sku = sku.into().trim().to_string();
        if sku.is_empty() {
            return Err(ProductError::EmptySku);
        }
        if sku.chars().count() > MAX_SKU_LEN {
            return Err(ProductError::SkuTooLong);
        }

        let name = name.into().trim().to_string();
        if name.is_empty() {
            return Err(ProductError::EmptyName);
        }
        if name.chars().count() > MAX_NAME_LEN {
            return Err(ProductError::NameTooLong);
        }

        if price < 0 {
            return Err(ProductError::NegativePrice);
        }

        if let Some(cost) = &cost_price
            && *cost < 0
        {
            return Err(ProductError::NegativeCostPrice);
        }

        if stock_quantity < 0 {
            return Err(ProductError::NegativeStock);
        }

        let description = description
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        self.sku = sku;
        self.name = name;
        self.description = description;
        self.category_id = category_id;
        self.brand_id = brand_id;
        self.price = price;
        self.cost_price = cost_price;
        self.stock_quantity = stock_quantity;
        self.is_tracked = is_tracked;
        self.is_active = is_active;
        self.updated_at = Timestamp::now();

        Ok(())
    }
}

/// Kesalahan aturan bisnis produk.
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum ProductError {
    #[error("SKU wajib diisi")]
    EmptySku,
    #[error("SKU maksimal {MAX_SKU_LEN} karakter")]
    SkuTooLong,
    #[error("nama produk wajib diisi")]
    EmptyName,
    #[error("nama produk maksimal {MAX_NAME_LEN} karakter")]
    NameTooLong,
    #[error("harga tidak boleh negatif")]
    NegativePrice,
    #[error("harga pokok tidak boleh negatif")]
    NegativeCostPrice,
    #[error("stok tidak boleh negatif")]
    NegativeStock,
}

#[cfg(test)]
mod tests {
    use super::*;
    use bigdecimal::BigDecimal;
    use std::str::FromStr;

    #[test]
    fn product_baru_merapikan_spasi() {
        let product = Product::new(
            "  SKU-001  ",
            "  Produk A  ",
            Some("  deskripsi  ".into()),
            None,
            None,
            BigDecimal::from_str("12500.50").expect("desimal valid"),
            Some(BigDecimal::from_str("10000.00").expect("desimal valid")),
            5,
            true,
        )
        .expect("data valid");

        assert_eq!(product.sku, "SKU-001");
        assert_eq!(product.name, "Produk A");
        assert_eq!(product.description.as_deref(), Some("deskripsi"));
        assert!(product.is_active);
        assert!(product.is_tracked);
    }

    #[test]
    fn product_menolak_sku_kosong() {
        let err = Product::new(
            "   ",
            "Produk",
            None,
            None,
            None,
            BigDecimal::from(0),
            None,
            0,
            true,
        )
        .expect_err("SKU kosong harus ditolak");

        assert_eq!(err, ProductError::EmptySku);
    }

    #[test]
    fn product_menolak_harga_negatif() {
        let err = Product::new(
            "SKU",
            "Produk",
            None,
            None,
            None,
            BigDecimal::from(-1),
            None,
            0,
            true,
        )
        .expect_err("harga negatif harus ditolak");

        assert_eq!(err, ProductError::NegativePrice);
    }
}
