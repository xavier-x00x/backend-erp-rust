//! Entity `PromotionTargetItem`.

use uuid::Uuid;

/// Item produk yang masuk grup syarat atau target hadiah promo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PromotionTargetItem {
    pub id: Uuid,
    pub promotion_id: Uuid,
    pub product_id: Uuid,
    pub is_condition: bool,
}

impl PromotionTargetItem {
    pub fn new(promotion_id: Uuid, product_id: Uuid, is_condition: bool) -> Self {
        Self {
            id: Uuid::now_v7(),
            promotion_id,
            product_id,
            is_condition,
        }
    }
}
