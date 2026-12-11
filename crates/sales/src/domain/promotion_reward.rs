//! Entity `PromotionReward` dan aturan bisnisnya.

use bigdecimal::{BigDecimal, Signed};
use uuid::Uuid;

/// Jenis hadiah promo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RewardType {
    DiscountPct,
    DiscountFixed,
    FreeItem,
    SpecialPrice,
}

impl RewardType {
    pub fn parse(value: &str) -> Result<Self, PromotionRewardError> {
        match value.trim().to_lowercase().as_str() {
            "discount_pct" => Ok(Self::DiscountPct),
            "discount_fixed" => Ok(Self::DiscountFixed),
            "free_item" => Ok(Self::FreeItem),
            "special_price" => Ok(Self::SpecialPrice),
            _ => Err(PromotionRewardError::InvalidRewardType),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::DiscountPct => "discount_pct",
            Self::DiscountFixed => "discount_fixed",
            Self::FreeItem => "free_item",
            Self::SpecialPrice => "special_price",
        }
    }
}

/// Jenis target hadiah promo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RewardTargetType {
    Product,
    Category,
    CartTotal,
    CustomGroup,
}

impl RewardTargetType {
    pub fn parse(value: &str) -> Result<Self, PromotionRewardError> {
        match value.trim().to_lowercase().as_str() {
            "product" => Ok(Self::Product),
            "category" => Ok(Self::Category),
            "cart_total" => Ok(Self::CartTotal),
            "custom_group" => Ok(Self::CustomGroup),
            _ => Err(PromotionRewardError::InvalidTargetType),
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
pub enum PromotionRewardError {
    #[error("tipe hadiah promo tidak dikenal")]
    InvalidRewardType,
    #[error("tipe target hadiah promo tidak dikenal")]
    InvalidTargetType,
    #[error("nilai hadiah promo tidak boleh negatif")]
    NegativeRewardValue,
    #[error("batas diskon maksimum tidak boleh negatif")]
    NegativeMaxDiscount,
    #[error("batas per pelanggan tidak boleh negatif")]
    NegativeLimit,
}

/// Hadiah promo.
#[derive(Debug, Clone, PartialEq)]
pub struct PromotionReward {
    pub id: Uuid,
    pub promotion_id: Uuid,
    pub reward_type: RewardType,
    pub target_type: RewardTargetType,
    pub target_id: Option<Uuid>,
    pub reward_value: BigDecimal,
    pub max_discount_amount: Option<BigDecimal>,
    pub limit_per_customer: Option<i32>,
}

impl PromotionReward {
    pub fn new(
        promotion_id: Uuid,
        reward_type: RewardType,
        target_type: RewardTargetType,
        target_id: Option<Uuid>,
        reward_value: BigDecimal,
        max_discount_amount: Option<BigDecimal>,
        limit_per_customer: Option<i32>,
    ) -> Result<Self, PromotionRewardError> {
        if reward_value.is_negative() {
            return Err(PromotionRewardError::NegativeRewardValue);
        }
        if let Some(value) = &max_discount_amount
            && value.is_negative()
        {
            return Err(PromotionRewardError::NegativeMaxDiscount);
        }
        if let Some(limit) = limit_per_customer
            && limit < 0
        {
            return Err(PromotionRewardError::NegativeLimit);
        }
        Ok(Self {
            id: Uuid::now_v7(),
            promotion_id,
            reward_type,
            target_type,
            target_id,
            reward_value,
            max_discount_amount,
            limit_per_customer,
        })
    }
}
