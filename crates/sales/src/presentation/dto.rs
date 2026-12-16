use crate::domain::customer::Customer;
use crate::domain::point_exclusion::PointExclusion;
use crate::domain::pos_invoice::{PosInvoice, PosInvoiceItem};
use crate::domain::pos_register::PosRegister;
use crate::domain::pos_return::{PosReturn, PosReturnItem};
use crate::domain::pos_session::PosSession;
use crate::domain::promotion::Promotion;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct CreateCustomerRequest {
    pub code: String,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub tax_id: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateCustomerRequest {
    pub code: String,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub tax_id: Option<String>,
    pub is_active: bool,
}

#[derive(serde::Serialize)]
pub struct CustomerResponse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub tax_id: Option<String>,
    pub is_active: bool,
}

impl From<&Customer> for CustomerResponse {
    fn from(customer: &Customer) -> Self {
        Self {
            id: customer.id,
            code: customer.code.clone(),
            name: customer.name.clone(),
            email: customer.email.clone(),
            phone: customer.phone.clone(),
            address: customer.address.clone(),
            tax_id: customer.tax_id.clone(),
            is_active: customer.is_active,
        }
    }
}

#[derive(Deserialize)]
pub struct CreatePosRegisterRequest {
    pub name: String,
    pub code: String,
    /// Dikirim sebagai string, mis. "150000.50"; kosong berarti 0.
    pub starting_cash: Option<String>,
    pub warehouse_id: Option<Uuid>,
    pub store_id: Option<Uuid>,
}

#[derive(Deserialize)]
pub struct UpdatePosRegisterRequest {
    pub name: String,
    pub code: String,
    pub starting_cash: String,
    pub status: String,
}

#[derive(serde::Serialize)]
pub struct PosRegisterResponse {
    pub id: Uuid,
    pub name: String,
    pub code: String,
    pub status: String,
    pub starting_cash: String,
    pub store_id: Option<Uuid>,
}

impl From<&PosRegister> for PosRegisterResponse {
    fn from(register: &PosRegister) -> Self {
        Self {
            id: register.id,
            name: register.name.clone(),
            code: register.code.clone(),
            status: register.status.as_str().to_string(),
            starting_cash: register.starting_cash.to_string(),
            store_id: register.store_id,
        }
    }
}

#[derive(Deserialize)]
pub struct OpenPosSessionRequest {
    pub pos_register_id: Uuid,
    pub user_id: Uuid,
    /// Dikirim sebagai string; kosong berarti 0.
    pub start_cash: Option<String>,
}

#[derive(Deserialize)]
pub struct CreatePosInvoiceItemRequest {
    pub product_id: Uuid,
    pub quantity: bigdecimal::BigDecimal,
}

#[derive(Deserialize)]
pub struct CreatePosInvoiceRequest {
    pub pos_session_id: Uuid,
    pub customer_id: Option<Uuid>,
    pub server_user_id: Option<Uuid>,
    pub payment_method: Option<String>,
    /// Dikirim sebagai string; kosong berarti 0.
    pub discount_amount: Option<String>,
    /// Dikirim sebagai string; kosong berarti 0.
    pub tax_amount: Option<String>,
    pub items: Vec<CreatePosInvoiceItemRequest>,
}

#[derive(serde::Serialize)]
pub struct PosInvoiceItemResponse {
    pub id: Uuid,
    pub product_id: Uuid,
    pub quantity: bigdecimal::BigDecimal,
    pub unit_price: String,
    pub total_price: String,
}

impl From<&PosInvoiceItem> for PosInvoiceItemResponse {
    fn from(item: &PosInvoiceItem) -> Self {
        Self {
            id: item.id,
            product_id: item.product_id,
            quantity: quantity(&item.quantity),
            unit_price: item.unit_price.to_string(),
            total_price: item.total_price.to_string(),
        }
    }
}

#[derive(serde::Serialize)]
pub struct PosInvoiceResponse {
    pub id: Uuid,
    pub pos_session_id: Uuid,
    pub store_id: Option<Uuid>,
    pub customer_id: Option<Uuid>,
    pub server_user_id: Option<Uuid>,
    pub subtotal: String,
    pub discount_amount: String,
    pub tax_amount: String,
    pub total_amount: String,
    pub payment_method: Option<String>,
    pub status: String,
    pub is_z_closed: bool,
    pub voided_by_id: Option<Uuid>,
    pub void_reason: Option<String>,
    pub voided_at: Option<jiff::Timestamp>,
    pub created_at: jiff::Timestamp,
    pub items: Vec<PosInvoiceItemResponse>,
    pub returns: Vec<PosReturnResponse>,
}

impl PosInvoiceResponse {
    /// Response invoice beserta baris dan retur; daftar memakai kosong.
    pub fn from_parts(
        invoice: &PosInvoice,
        items: &[PosInvoiceItem],
        returns: &[PosReturnResponse],
    ) -> Self {
        Self {
            id: invoice.id,
            pos_session_id: invoice.pos_session_id,
            store_id: invoice.store_id,
            customer_id: invoice.customer_id,
            server_user_id: invoice.server_user_id,
            subtotal: invoice.subtotal.to_string(),
            discount_amount: invoice.discount_amount.to_string(),
            tax_amount: invoice.tax_amount.to_string(),
            total_amount: invoice.total_amount.to_string(),
            payment_method: invoice.payment_method.clone(),
            status: invoice.status.clone(),
            is_z_closed: invoice.is_z_closed,
            voided_by_id: invoice.voided_by_id,
            void_reason: invoice.void_reason.clone(),
            voided_at: invoice.voided_at,
            created_at: invoice.created_at,
            items: items.iter().map(PosInvoiceItemResponse::from).collect(),
            returns: returns.to_vec(),
        }
    }
}

#[derive(Deserialize)]
pub struct CreatePosReturnItemRequest {
    pub product_id: Uuid,
    pub quantity: bigdecimal::BigDecimal,
}

#[derive(Deserialize)]
pub struct CreatePosReturnRequest {
    pub pos_invoice_id: Uuid,
    pub reason: Option<String>,
    pub items: Vec<CreatePosReturnItemRequest>,
}

#[derive(serde::Serialize, Clone)]
pub struct PosReturnItemResponse {
    pub id: Uuid,
    pub product_id: Uuid,
    pub quantity: bigdecimal::BigDecimal,
    pub refund_amount: String,
}

/// Kuantitas pada respons selalu memakai tiga angka desimal.
fn quantity(value: &bigdecimal::BigDecimal) -> bigdecimal::BigDecimal {
    value.with_scale(3)
}

impl From<&PosReturnItem> for PosReturnItemResponse {
    fn from(item: &PosReturnItem) -> Self {
        Self {
            id: item.id,
            product_id: item.product_id,
            quantity: quantity(&item.quantity),
            refund_amount: item.refund_amount.to_string(),
        }
    }
}

#[derive(serde::Serialize, Clone)]
pub struct PosReturnResponse {
    pub id: Uuid,
    pub pos_session_id: Uuid,
    pub store_id: Option<Uuid>,
    pub customer_id: Option<Uuid>,
    pub pos_invoice_id: Uuid,
    pub reason: Option<String>,
    pub total_amount: String,
    pub status: String,
    pub created_at: jiff::Timestamp,
    pub items: Vec<PosReturnItemResponse>,
}

impl PosReturnResponse {
    /// Response retur beserta barisnya; daftar memakai `items` kosong.
    pub fn from_parts(pos_return: &PosReturn, items: &[PosReturnItem]) -> Self {
        Self {
            id: pos_return.id,
            pos_session_id: pos_return.pos_session_id,
            store_id: pos_return.store_id,
            customer_id: pos_return.customer_id,
            pos_invoice_id: pos_return.pos_invoice_id,
            reason: pos_return.reason.clone(),
            total_amount: pos_return.total_amount.to_string(),
            status: pos_return.status.clone(),
            created_at: pos_return.created_at,
            items: items.iter().map(PosReturnItemResponse::from).collect(),
        }
    }
}

#[derive(Deserialize)]
pub struct ClosePosSessionRequest {
    /// Kas aktual hasil hitung laci, dikirim sebagai string.
    pub actual_cash: String,
}

#[derive(serde::Serialize)]
pub struct PosSessionResponse {
    pub id: Uuid,
    pub pos_register_id: Uuid,
    pub store_id: Option<Uuid>,
    pub user_id: Uuid,
    pub start_time: jiff::Timestamp,
    pub end_time: Option<jiff::Timestamp>,
    pub start_cash: String,
    pub expected_cash: String,
    pub end_cash: Option<String>,
    pub cash_difference: Option<String>,
    pub status: String,
    pub z_report_generated: bool,
}

impl From<&PosSession> for PosSessionResponse {
    fn from(session: &PosSession) -> Self {
        Self {
            id: session.id,
            pos_register_id: session.pos_register_id,
            store_id: session.store_id,
            user_id: session.user_id,
            start_time: session.start_time,
            end_time: session.end_time,
            start_cash: session.start_cash.to_string(),
            expected_cash: session.expected_cash.to_string(),
            end_cash: session.end_cash.as_ref().map(ToString::to_string),
            cash_difference: session.cash_difference.as_ref().map(ToString::to_string),
            status: session.status.as_str().to_string(),
            z_report_generated: session.z_report_generated,
        }
    }
}

#[derive(Deserialize)]
pub struct CreatePromotionRequest {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub promotion_type: String,
    pub value: String,
    pub start_date: jiff::Timestamp,
    pub end_date: jiff::Timestamp,
    pub is_active: Option<bool>,
    pub usage_limit: Option<i32>,
    pub priority: Option<i32>,
    pub is_stackable: Option<bool>,
    pub apply_multiple: Option<bool>,
    pub max_applications: Option<i32>,
    pub limit_per_customer: Option<i32>,
    pub limit_reset_period: Option<String>,
    pub sponsor_supplier_id: Option<Uuid>,
    pub supplier_funding_pct: Option<String>,
    pub store_id: Option<Uuid>,
    pub product_ids: Option<Vec<Uuid>>,
}

#[derive(Deserialize)]
pub struct UpdatePromotionRequest {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub promotion_type: String,
    pub value: String,
    pub start_date: jiff::Timestamp,
    pub end_date: jiff::Timestamp,
    pub is_active: bool,
    pub usage_limit: Option<i32>,
    pub times_used: Option<i32>,
    pub priority: Option<i32>,
    pub is_stackable: Option<bool>,
    pub apply_multiple: Option<bool>,
    pub max_applications: Option<i32>,
    pub limit_per_customer: Option<i32>,
    pub limit_reset_period: Option<String>,
    pub sponsor_supplier_id: Option<Uuid>,
    pub supplier_funding_pct: Option<String>,
    pub store_id: Option<Uuid>,
    pub product_ids: Option<Vec<Uuid>>,
}

#[derive(serde::Serialize, Clone)]
pub struct PromotionResponse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub promotion_type: String,
    pub value: String,
    pub start_date: jiff::Timestamp,
    pub end_date: jiff::Timestamp,
    pub is_active: bool,
    pub usage_limit: Option<i32>,
    pub times_used: i32,
    pub priority: i32,
    pub is_stackable: bool,
    pub apply_multiple: bool,
    pub max_applications: Option<i32>,
    pub limit_per_customer: Option<i32>,
    pub limit_reset_period: Option<String>,
    pub sponsor_supplier_id: Option<Uuid>,
    pub supplier_funding_pct: String,
    pub store_id: Option<Uuid>,
    pub product_ids: Vec<Uuid>,
    pub created_at: jiff::Timestamp,
    pub updated_at: jiff::Timestamp,
}

impl From<&Promotion> for PromotionResponse {
    fn from(promotion: &Promotion) -> Self {
        Self {
            id: promotion.id,
            code: promotion.code.clone(),
            name: promotion.name.clone(),
            description: promotion.description.clone(),
            promotion_type: promotion.promotion_type.as_str().to_string(),
            value: promotion.value.to_string(),
            start_date: promotion.start_date,
            end_date: promotion.end_date,
            is_active: promotion.is_active,
            usage_limit: promotion.usage_limit,
            times_used: promotion.times_used,
            priority: promotion.priority,
            is_stackable: promotion.is_stackable,
            apply_multiple: promotion.apply_multiple,
            max_applications: promotion.max_applications,
            limit_per_customer: promotion.limit_per_customer,
            limit_reset_period: promotion.limit_reset_period.map(|p| p.as_str().to_string()),
            sponsor_supplier_id: promotion.sponsor_supplier_id,
            supplier_funding_pct: promotion.supplier_funding_pct.to_string(),
            store_id: promotion.store_id,
            product_ids: promotion.product_ids.clone(),
            created_at: promotion.created_at,
            updated_at: promotion.updated_at,
        }
    }
}

#[derive(Deserialize)]
pub struct CreatePromotionConditionRequest {
    pub promotion_id: Uuid,
    pub condition_type: String,
    pub target_type: String,
    pub target_id: Option<Uuid>,
    pub required_value: String,
}

#[derive(serde::Serialize, Clone)]
pub struct PromotionConditionResponse {
    pub id: Uuid,
    pub promotion_id: Uuid,
    pub condition_type: String,
    pub target_type: String,
    pub target_id: Option<Uuid>,
    pub required_value: String,
}

impl From<&crate::domain::promotion_condition::PromotionCondition> for PromotionConditionResponse {
    fn from(value: &crate::domain::promotion_condition::PromotionCondition) -> Self {
        Self {
            id: value.id,
            promotion_id: value.promotion_id,
            condition_type: value.condition_type.as_str().to_string(),
            target_type: value.target_type.as_str().to_string(),
            target_id: value.target_id,
            required_value: value.required_value.to_string(),
        }
    }
}

#[derive(Deserialize)]
pub struct CreatePromotionRewardRequest {
    pub promotion_id: Uuid,
    pub reward_type: String,
    pub target_type: String,
    pub target_id: Option<Uuid>,
    pub reward_value: String,
    pub max_discount_amount: Option<String>,
    pub limit_per_customer: Option<i32>,
}

#[derive(serde::Serialize, Clone)]
pub struct PromotionRewardResponse {
    pub id: Uuid,
    pub promotion_id: Uuid,
    pub reward_type: String,
    pub target_type: String,
    pub target_id: Option<Uuid>,
    pub reward_value: String,
    pub max_discount_amount: Option<String>,
    pub limit_per_customer: Option<i32>,
}

impl From<&crate::domain::promotion_reward::PromotionReward> for PromotionRewardResponse {
    fn from(value: &crate::domain::promotion_reward::PromotionReward) -> Self {
        Self {
            id: value.id,
            promotion_id: value.promotion_id,
            reward_type: value.reward_type.as_str().to_string(),
            target_type: value.target_type.as_str().to_string(),
            target_id: value.target_id,
            reward_value: value.reward_value.to_string(),
            max_discount_amount: value.max_discount_amount.as_ref().map(ToString::to_string),
            limit_per_customer: value.limit_per_customer,
        }
    }
}

#[derive(Deserialize)]
pub struct CreatePromotionTargetItemRequest {
    pub promotion_id: Uuid,
    pub product_id: Uuid,
    pub is_condition: bool,
}

#[derive(serde::Serialize, Clone)]
pub struct PromotionTargetItemResponse {
    pub id: Uuid,
    pub promotion_id: Uuid,
    pub product_id: Uuid,
    pub is_condition: bool,
}

impl From<&crate::domain::promotion_target_item::PromotionTargetItem>
    for PromotionTargetItemResponse
{
    fn from(value: &crate::domain::promotion_target_item::PromotionTargetItem) -> Self {
        Self {
            id: value.id,
            promotion_id: value.promotion_id,
            product_id: value.product_id,
            is_condition: value.is_condition,
        }
    }
}

#[derive(Deserialize)]
pub struct CreatePromotionUsageLogRequest {
    pub promotion_id: Uuid,
    pub customer_id: Option<Uuid>,
    pub product_id: Option<Uuid>,
    pub usage_date: String,
    pub qty_used: bigdecimal::BigDecimal,
}

#[derive(serde::Serialize, Clone)]
pub struct PromotionUsageLogResponse {
    pub id: Uuid,
    pub promotion_id: Uuid,
    pub customer_id: Option<Uuid>,
    pub product_id: Option<Uuid>,
    pub usage_date: String,
    pub qty_used: bigdecimal::BigDecimal,
}

impl From<&crate::domain::promotion_usage_log::PromotionUsageLog> for PromotionUsageLogResponse {
    fn from(value: &crate::domain::promotion_usage_log::PromotionUsageLog) -> Self {
        Self {
            id: value.id,
            promotion_id: value.promotion_id,
            customer_id: value.customer_id,
            product_id: value.product_id,
            usage_date: value.usage_date.to_string(),
            qty_used: quantity(&value.qty_used),
        }
    }
}

#[derive(Deserialize)]
pub struct CreateSalesItemPromotionRequest {
    pub pos_invoice_item_id: Uuid,
    pub promotion_id: Uuid,
    pub discount_amount: String,
    pub store_burden: String,
    pub supplier_burden: String,
}

#[derive(serde::Serialize, Clone)]
pub struct SalesItemPromotionResponse {
    pub id: Uuid,
    pub pos_invoice_item_id: Uuid,
    pub promotion_id: Uuid,
    pub discount_amount: String,
    pub store_burden: String,
    pub supplier_burden: String,
}

impl From<&crate::domain::sales_item_promotion::SalesItemPromotion> for SalesItemPromotionResponse {
    fn from(value: &crate::domain::sales_item_promotion::SalesItemPromotion) -> Self {
        Self {
            id: value.id,
            pos_invoice_item_id: value.pos_invoice_item_id,
            promotion_id: value.promotion_id,
            discount_amount: value.discount_amount.to_string(),
            store_burden: value.store_burden.to_string(),
            supplier_burden: value.supplier_burden.to_string(),
        }
    }
}

#[derive(serde::Deserialize)]
pub struct CreatePointExclusionRequest {
    pub store_id: Option<Uuid>,
    pub store_name: Option<String>,
    pub target_type: String,
    pub target_id: Uuid,
    pub target_name: Option<String>,
    pub reason: Option<String>,
}

#[derive(serde::Serialize, Clone)]
pub struct PointExclusionResponse {
    pub id: Uuid,
    pub store_id: Option<Uuid>,
    pub store_name: Option<String>,
    pub target_type: String,
    pub target_id: Uuid,
    pub target_name: Option<String>,
    pub reason: Option<String>,
    pub is_active: bool,
}

impl From<&PointExclusion> for PointExclusionResponse {
    fn from(pe: &PointExclusion) -> Self {
        Self {
            id: pe.id,
            store_id: pe.store_id,
            store_name: pe.store_name.clone(),
            target_type: pe.target_type.clone(),
            target_id: pe.target_id,
            target_name: pe.target_name.clone(),
            reason: pe.reason.clone(),
            is_active: pe.is_active,
        }
    }
}
