//! Entity `SalesItemPromotion` (riwayat promo terpakai).

use bigdecimal::BigDecimal;
use uuid::Uuid;

/// Riwayat potongan promo pada satu baris item struk.
#[derive(Debug, Clone, PartialEq)]
pub struct SalesItemPromotion {
    pub id: Uuid,
    pub pos_invoice_item_id: Uuid,
    pub promotion_id: Uuid,
    pub discount_amount: BigDecimal,
    pub store_burden: BigDecimal,
    pub supplier_burden: BigDecimal,
}

impl SalesItemPromotion {
    pub fn new(
        pos_invoice_item_id: Uuid,
        promotion_id: Uuid,
        discount_amount: BigDecimal,
        store_burden: BigDecimal,
        supplier_burden: BigDecimal,
    ) -> Self {
        Self {
            id: Uuid::now_v7(),
            pos_invoice_item_id,
            promotion_id,
            discount_amount,
            store_burden,
            supplier_burden,
        }
    }
}
