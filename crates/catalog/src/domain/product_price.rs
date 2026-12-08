//! Entity `ProductPrice` dan aturan bisnisnya.

use bigdecimal::BigDecimal;
use jiff::Timestamp;
use uuid::Uuid;

/// Harga produk pada daftar harga tertentu dan satuan tertentu.
#[derive(Debug, Clone, PartialEq)]
pub struct ProductPrice {
    pub id: Uuid,
    pub price_list_id: Uuid,
    pub product_id: Uuid,
    pub uom_id: Uuid,
    pub markup_pct: BigDecimal,
    pub sell_price: BigDecimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ProductPrice {
    /// Membuat harga produk baru.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        price_list_id: Uuid,
        product_id: Uuid,
        uom_id: Uuid,
        markup_pct: BigDecimal,
        sell_price: BigDecimal,
    ) -> Result<Self, ProductPriceError> {
        if markup_pct < 0 {
            return Err(ProductPriceError::NegativeMarkup);
        }
        if sell_price < 0 {
            return Err(ProductPriceError::NegativeSellPrice);
        }

        let now = Timestamp::now();
        Ok(Self {
            id: Uuid::now_v7(),
            price_list_id,
            product_id,
            uom_id,
            markup_pct,
            sell_price,
            created_at: now,
            updated_at: now,
        })
    }

    /// Memperbarui harga produk.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        price_list_id: Uuid,
        product_id: Uuid,
        uom_id: Uuid,
        markup_pct: BigDecimal,
        sell_price: BigDecimal,
    ) -> Result<(), ProductPriceError> {
        if markup_pct < 0 {
            return Err(ProductPriceError::NegativeMarkup);
        }
        if sell_price < 0 {
            return Err(ProductPriceError::NegativeSellPrice);
        }

        self.price_list_id = price_list_id;
        self.product_id = product_id;
        self.uom_id = uom_id;
        self.markup_pct = markup_pct;
        self.sell_price = sell_price;
        self.updated_at = Timestamp::now();

        Ok(())
    }
}

/// Kesalahan aturan bisnis harga produk.
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum ProductPriceError {
    #[error("persentase markup tidak boleh negatif")]
    NegativeMarkup,
    #[error("harga jual tidak boleh negatif")]
    NegativeSellPrice,
}

#[cfg(test)]
mod tests {
    use super::*;
    use bigdecimal::BigDecimal;
    use std::str::FromStr;

    #[test]
    fn product_price_menolak_harga_jual_negatif() {
        let err = ProductPrice::new(
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
            BigDecimal::from(0),
            BigDecimal::from(-1),
        )
        .expect_err("harga jual negatif harus ditolak");

        assert_eq!(err, ProductPriceError::NegativeSellPrice);
    }

    #[test]
    fn product_price_valid() {
        let price = ProductPrice::new(
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
            BigDecimal::from_str("10").expect("desimal valid"),
            BigDecimal::from_str("100").expect("desimal valid"),
        )
        .expect("data valid");

        assert_eq!(price.sell_price, BigDecimal::from(100));
    }
}
