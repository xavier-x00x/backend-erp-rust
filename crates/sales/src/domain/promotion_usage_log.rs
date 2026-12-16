//! Entity `PromotionUsageLog`.

use bigdecimal::BigDecimal;
use time::Date;
use uuid::Uuid;

/// Pencatatan pemakaian kuota promo per pelanggan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromotionUsageLog {
    pub id: Uuid,
    pub promotion_id: Uuid,
    pub customer_id: Option<Uuid>,
    pub product_id: Option<Uuid>,
    pub usage_date: Date,
    pub qty_used: BigDecimal,
}

impl PromotionUsageLog {
    pub fn new(
        promotion_id: Uuid,
        customer_id: Option<Uuid>,
        product_id: Option<Uuid>,
        usage_date: Date,
        qty_used: BigDecimal,
    ) -> Self {
        let qty_used = if qty_used < 0 {
            BigDecimal::from(0)
        } else {
            qty_used
        };
        Self {
            id: Uuid::now_v7(),
            promotion_id,
            customer_id,
            product_id,
            usage_date,
            qty_used,
        }
    }
}
