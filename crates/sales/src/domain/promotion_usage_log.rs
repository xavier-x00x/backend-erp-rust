//! Entity `PromotionUsageLog`.

use jiff::civil::Date;
use uuid::Uuid;

/// Pencatatan pemakaian kuota promo per pelanggan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromotionUsageLog {
    pub id: Uuid,
    pub promotion_id: Uuid,
    pub customer_id: Option<Uuid>,
    pub product_id: Option<Uuid>,
    pub usage_date: Date,
    pub qty_used: i32,
}

impl PromotionUsageLog {
    pub fn new(
        promotion_id: Uuid,
        customer_id: Option<Uuid>,
        product_id: Option<Uuid>,
        usage_date: Date,
        qty_used: i32,
    ) -> Self {
        Self {
            id: Uuid::now_v7(),
            promotion_id,
            customer_id,
            product_id,
            usage_date,
            qty_used: qty_used.max(0),
        }
    }
}
