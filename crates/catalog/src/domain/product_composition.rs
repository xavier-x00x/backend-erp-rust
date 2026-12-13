//! Entity `ProductComposition` (BOM) dan aturan bisnisnya.

use bigdecimal::BigDecimal;
use jiff::Timestamp;
use uuid::Uuid;

/// Komposisi produk (BOM). Satu baris menyatakan bahwa `parent_product_id`
/// terdiri dari `quantity` unit `component_product_id`.
#[derive(Debug, Clone, PartialEq)]
pub struct ProductComposition {
    pub id: Uuid,
    pub parent_product_id: Uuid,
    pub component_product_id: Uuid,
    pub quantity: BigDecimal,
    pub scrap_percentage: BigDecimal,
    pub uom_id: Uuid,
    pub work_center_id: Option<Uuid>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

impl ProductComposition {
    /// Membuat komposisi produk baru.
    pub fn new(
        parent_product_id: Uuid,
        component_product_id: Uuid,
        quantity: BigDecimal,
        scrap_percentage: BigDecimal,
        uom_id: Uuid,
        work_center_id: Option<Uuid>,
    ) -> Result<Self, ProductCompositionError> {
        if parent_product_id == component_product_id {
            return Err(ProductCompositionError::SelfReference);
        }
        if quantity <= 0 {
            return Err(ProductCompositionError::NonPositiveQuantity);
        }
        if scrap_percentage < 0 {
            return Err(ProductCompositionError::NegativeScrap);
        }

        Ok(Self {
            id: Uuid::now_v7(),
            parent_product_id,
            component_product_id,
            quantity,
            scrap_percentage,
            uom_id,
            work_center_id,
            deleted_at: None,
            created_at: Timestamp::now(),
        })
    }

    /// Memperbarui komposisi produk.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        parent_product_id: Uuid,
        component_product_id: Uuid,
        quantity: BigDecimal,
        scrap_percentage: BigDecimal,
        uom_id: Uuid,
        work_center_id: Option<Uuid>,
    ) -> Result<(), ProductCompositionError> {
        if parent_product_id == component_product_id {
            return Err(ProductCompositionError::SelfReference);
        }
        if quantity <= 0 {
            return Err(ProductCompositionError::NonPositiveQuantity);
        }
        if scrap_percentage < 0 {
            return Err(ProductCompositionError::NegativeScrap);
        }

        self.parent_product_id = parent_product_id;
        self.component_product_id = component_product_id;
        self.quantity = quantity;
        self.scrap_percentage = scrap_percentage;
        self.uom_id = uom_id;
        self.work_center_id = work_center_id;

        Ok(())
    }
}

/// Kesalahan aturan bisnis komposisi produk.
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum ProductCompositionError {
    #[error("produk tidak boleh menjadi komponen dirinya sendiri")]
    SelfReference,
    #[error("kuantitas harus lebih dari 0")]
    NonPositiveQuantity,
    #[error("persentase susut tidak boleh negatif")]
    NegativeScrap,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decimal(value: i32) -> BigDecimal {
        BigDecimal::from(value)
    }

    #[test]
    fn komposisi_menolak_referensi_diri() {
        let id = Uuid::now_v7();

        let err = ProductComposition::new(id, id, decimal(1), decimal(0), Uuid::now_v7(), None)
            .expect_err("referensi diri harus ditolak");

        assert_eq!(err, ProductCompositionError::SelfReference);
    }

    #[test]
    fn komposisi_menolak_kuantitas_non_positif() {
        let err = ProductComposition::new(
            Uuid::now_v7(),
            Uuid::now_v7(),
            decimal(0),
            decimal(0),
            Uuid::now_v7(),
            None,
        )
        .expect_err("kuantitas 0 harus ditolak");

        assert_eq!(err, ProductCompositionError::NonPositiveQuantity);
    }

    #[test]
    fn komposisi_valid() {
        let composition = ProductComposition::new(
            Uuid::now_v7(),
            Uuid::now_v7(),
            decimal(2),
            decimal(0),
            Uuid::now_v7(),
            None,
        )
        .expect("data valid");

        assert_eq!(composition.quantity, decimal(2));
    }
}
