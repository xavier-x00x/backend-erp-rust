//! Entity `ProductUomConversion` dan aturan bisnisnya.

use bigdecimal::BigDecimal;
use jiff::Timestamp;
use uuid::Uuid;

/// Konversi satuan produk, termasuk dimensi dan berat.
#[derive(Debug, Clone, PartialEq)]
pub struct ProductUomConversion {
    pub id: Uuid,
    pub product_id: Uuid,
    pub uom_id: Uuid,
    pub conversion_rate: BigDecimal,
    pub barcode: Option<String>,
    pub length: BigDecimal,
    pub width: BigDecimal,
    pub height: BigDecimal,
    pub weight: BigDecimal,
    pub is_stackable: bool,
    pub max_stack_layer: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ProductUomConversion {
    /// Membuat konversi satuan produk baru.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        product_id: Uuid,
        uom_id: Uuid,
        conversion_rate: BigDecimal,
        barcode: Option<String>,
        length: BigDecimal,
        width: BigDecimal,
        height: BigDecimal,
        weight: BigDecimal,
        is_stackable: bool,
        max_stack_layer: i32,
    ) -> Result<Self, ProductUomConversionError> {
        if conversion_rate <= 0 {
            return Err(ProductUomConversionError::NonPositiveRate);
        }
        if length < 0 || width < 0 || height < 0 || weight < 0 {
            return Err(ProductUomConversionError::NegativeDimension);
        }
        if max_stack_layer < 0 {
            return Err(ProductUomConversionError::NegativeStackLayer);
        }

        let barcode = barcode
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        let now = Timestamp::now();
        Ok(Self {
            id: Uuid::now_v7(),
            product_id,
            uom_id,
            conversion_rate,
            barcode,
            length,
            width,
            height,
            weight,
            is_stackable,
            max_stack_layer,
            created_at: now,
            updated_at: now,
        })
    }

    /// Memperbarui konversi satuan produk.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        product_id: Uuid,
        uom_id: Uuid,
        conversion_rate: BigDecimal,
        barcode: Option<String>,
        length: BigDecimal,
        width: BigDecimal,
        height: BigDecimal,
        weight: BigDecimal,
        is_stackable: bool,
        max_stack_layer: i32,
    ) -> Result<(), ProductUomConversionError> {
        if conversion_rate <= 0 {
            return Err(ProductUomConversionError::NonPositiveRate);
        }
        if length < 0 || width < 0 || height < 0 || weight < 0 {
            return Err(ProductUomConversionError::NegativeDimension);
        }
        if max_stack_layer < 0 {
            return Err(ProductUomConversionError::NegativeStackLayer);
        }

        let barcode = barcode
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        self.product_id = product_id;
        self.uom_id = uom_id;
        self.conversion_rate = conversion_rate;
        self.barcode = barcode;
        self.length = length;
        self.width = width;
        self.height = height;
        self.weight = weight;
        self.is_stackable = is_stackable;
        self.max_stack_layer = max_stack_layer;
        self.updated_at = Timestamp::now();

        Ok(())
    }
}

/// Kesalahan aturan bisnis konversi satuan produk.
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum ProductUomConversionError {
    #[error("tingkat konversi harus lebih dari 0")]
    NonPositiveRate,
    #[error("dimensi dan berat tidak boleh negatif")]
    NegativeDimension,
    #[error("maksimum tumpukan tidak boleh negatif")]
    NegativeStackLayer,
}

#[cfg(test)]
mod tests {
    use super::*;
    use bigdecimal::BigDecimal;
    use std::str::FromStr;

    #[test]
    fn conversion_menolak_rate_non_positif() {
        let err = ProductUomConversion::new(
            Uuid::now_v7(),
            Uuid::now_v7(),
            BigDecimal::from(0),
            None,
            BigDecimal::from(0),
            BigDecimal::from(0),
            BigDecimal::from(0),
            BigDecimal::from(0),
            false,
            0,
        )
        .expect_err("rate 0 harus ditolak");

        assert_eq!(err, ProductUomConversionError::NonPositiveRate);
    }

    #[test]
    fn conversion_menolak_dimensi_negatif() {
        let err = ProductUomConversion::new(
            Uuid::now_v7(),
            Uuid::now_v7(),
            BigDecimal::from(1),
            None,
            BigDecimal::from(-1),
            BigDecimal::from(0),
            BigDecimal::from(0),
            BigDecimal::from(0),
            false,
            0,
        )
        .expect_err("dimensi negatif harus ditolak");

        assert_eq!(err, ProductUomConversionError::NegativeDimension);
    }

    #[test]
    fn conversion_valid() {
        let conversion = ProductUomConversion::new(
            Uuid::now_v7(),
            Uuid::now_v7(),
            BigDecimal::from_str("2.5").expect("desimal valid"),
            Some("  BC-1  ".into()),
            BigDecimal::from_str("10").expect("desimal valid"),
            BigDecimal::from_str("5").expect("desimal valid"),
            BigDecimal::from_str("2").expect("desimal valid"),
            BigDecimal::from_str("1.25").expect("desimal valid"),
            true,
            3,
        )
        .expect("data valid");

        assert_eq!(conversion.barcode.as_deref(), Some("BC-1"));
        assert!(conversion.is_stackable);
    }
}
