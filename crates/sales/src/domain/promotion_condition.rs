//! Entity `PromotionCondition` dan aturan bisnisnya.

use bigdecimal::{BigDecimal, Signed};
use uuid::Uuid;

/// Jenis syarat promo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConditionType {
    MinQty,
    MinSpend,
    CustomerTier,
    PaymentMethod,
}

impl ConditionType {
    pub fn parse(value: &str) -> Result<Self, PromotionConditionError> {
        match value.trim().to_lowercase().as_str() {
            "min_qty" => Ok(Self::MinQty),
            "min_spend" => Ok(Self::MinSpend),
            "customer_tier" => Ok(Self::CustomerTier),
            "payment_method" => Ok(Self::PaymentMethod),
            _ => Err(PromotionConditionError::InvalidConditionType),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::MinQty => "min_qty",
            Self::MinSpend => "min_spend",
            Self::CustomerTier => "customer_tier",
            Self::PaymentMethod => "payment_method",
        }
    }
}

/// Jenis target syarat promo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetType {
    Product,
    Category,
    CartTotal,
    CustomGroup,
}

impl TargetType {
    pub fn parse(value: &str) -> Result<Self, PromotionConditionError> {
        match value.trim().to_lowercase().as_str() {
            "product" => Ok(Self::Product),
            "category" => Ok(Self::Category),
            "cart_total" => Ok(Self::CartTotal),
            "custom_group" => Ok(Self::CustomGroup),
            _ => Err(PromotionConditionError::InvalidTargetType),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Product => "product",
            Self::Category => "category",
            Self::CartTotal => "cart_total",
            Self::CustomGroup => "custom_group",
        }
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PromotionConditionError {
    #[error("tipe syarat promo tidak dikenal")]
    InvalidConditionType,
    #[error("tipe target promo tidak dikenal")]
    InvalidTargetType,
    #[error("nilai syarat promo tidak boleh negatif")]
    NegativeRequiredValue,
}

/// Syarat berlakunya promo.
#[derive(Debug, Clone, PartialEq)]
pub struct PromotionCondition {
    pub id: Uuid,
    pub promotion_id: Uuid,
    pub condition_type: ConditionType,
    pub target_type: TargetType,
    pub target_id: Option<Uuid>,
    pub required_value: BigDecimal,
}

impl PromotionCondition {
    pub fn new(
        promotion_id: Uuid,
        condition_type: ConditionType,
        target_type: TargetType,
        target_id: Option<Uuid>,
        required_value: BigDecimal,
    ) -> Result<Self, PromotionConditionError> {
        if required_value.is_negative() {
            return Err(PromotionConditionError::NegativeRequiredValue);
        }
        Ok(Self {
            id: Uuid::now_v7(),
            promotion_id,
            condition_type,
            target_type,
            target_id,
            required_value,
        })
    }
}
