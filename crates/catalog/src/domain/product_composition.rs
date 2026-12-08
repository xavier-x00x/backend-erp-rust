//! Entity `ProductComposition` (BOM) dan aturan bisnisnya.

use jiff::Timestamp;
use uuid::Uuid;

/// Komposisi produk (BOM). Satu baris menyatakan bahwa `product_id`
/// terdiri dari `quantity` unit `component_product_id`.
#[derive(Debug, Clone, PartialEq)]
pub struct ProductComposition {
    pub id: Uuid,
    pub product_id: Uuid,
    pub component_product_id: Uuid,
    pub quantity: i32,
    pub uom_id: Option<Uuid>,
    pub created_at: Timestamp,
}

impl ProductComposition {
    /// Membuat komposisi produk baru.
    pub fn new(
        product_id: Uuid,
        component_product_id: Uuid,
        quantity: i32,
        uom_id: Option<Uuid>,
    ) -> Result<Self, ProductCompositionError> {
        if product_id == component_product_id {
            return Err(ProductCompositionError::SelfReference);
        }
        if quantity <= 0 {
            return Err(ProductCompositionError::NonPositiveQuantity);
        }

        Ok(Self {
            id: Uuid::now_v7(),
            product_id,
            component_product_id,
            quantity,
            uom_id,
            created_at: Timestamp::now(),
        })
    }

    /// Memperbarui komposisi produk.
    pub fn update(
        &mut self,
        product_id: Uuid,
        component_product_id: Uuid,
        quantity: i32,
        uom_id: Option<Uuid>,
    ) -> Result<(), ProductCompositionError> {
        if product_id == component_product_id {
            return Err(ProductCompositionError::SelfReference);
        }
        if quantity <= 0 {
            return Err(ProductCompositionError::NonPositiveQuantity);
        }

        self.product_id = product_id;
        self.component_product_id = component_product_id;
        self.quantity = quantity;
        self.uom_id = uom_id;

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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn komposisi_menolak_referensi_diri() {
        let id = Uuid::now_v7();

        let err =
            ProductComposition::new(id, id, 1, None).expect_err("referensi diri harus ditolak");

        assert_eq!(err, ProductCompositionError::SelfReference);
    }

    #[test]
    fn komposisi_menolak_kuantitas_non_positif() {
        let err = ProductComposition::new(Uuid::now_v7(), Uuid::now_v7(), 0, None)
            .expect_err("kuantitas 0 harus ditolak");

        assert_eq!(err, ProductCompositionError::NonPositiveQuantity);
    }

    #[test]
    fn komposisi_valid() {
        let composition =
            ProductComposition::new(Uuid::now_v7(), Uuid::now_v7(), 2, None).expect("data valid");

        assert_eq!(composition.quantity, 2);
    }
}
