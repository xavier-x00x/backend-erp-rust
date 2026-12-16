use crate::domain::{
    goods_receipt::GoodsReceipt, goods_receipt_item::GoodsReceiptItem,
    product_supplier::ProductSupplier, purchase_invoice::PurchaseInvoice,
    purchase_invoice_item::PurchaseInvoiceItem, purchase_order::PurchaseOrder,
    purchase_order_item::PurchaseOrderItem, supplier::Supplier,
    supplier_category::SupplierCategory,
};
use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct CreateSupplierRequest {
    pub code: String,
    pub name: String,
    pub contact_person: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
}

/// Ubah supplier secara sebagian.
///
/// Field yang tidak dikirim memakai nilai lama. Field teks opsional yang
/// dikirim `null` atau string kosong akan dikosongkan.
#[derive(Deserialize)]
pub struct UpdateSupplierRequest {
    pub code: Option<String>,
    pub name: Option<String>,
    #[serde(default, deserialize_with = "double_option")]
    pub contact_person: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    pub email: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    pub phone: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    pub address: Option<Option<String>>,
    pub is_active: Option<bool>,
}

/// Membedakan field yang tidak dikirim (`None`) dari `null` (`Some(None)`).
fn double_option<'de, D, T>(de: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    Deserialize::deserialize(de).map(Some)
}

#[derive(serde::Serialize)]
pub struct SupplierResponse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub contact_person: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub is_active: bool,
}

impl From<&Supplier> for SupplierResponse {
    fn from(supplier: &Supplier) -> Self {
        Self {
            id: supplier.id,
            code: supplier.code.clone(),
            name: supplier.name.clone(),
            contact_person: supplier.contact_person.clone(),
            email: supplier.email.clone(),
            phone: supplier.phone.clone(),
            address: supplier.address.clone(),
            is_active: supplier.is_active,
        }
    }
}

#[derive(Deserialize)]
pub struct CreateSupplierCategoryRequest {
    pub name: String,
    pub description: Option<String>,
}

/// Ubah kategori supplier secara sebagian.
///
/// Field yang tidak dikirim memakai nilai lama. `description` yang dikirim
/// `null` atau string kosong akan dikosongkan.
#[derive(Deserialize)]
pub struct UpdateSupplierCategoryRequest {
    pub name: Option<String>,
    #[serde(default, deserialize_with = "double_option")]
    pub description: Option<Option<String>>,
    pub is_active: Option<bool>,
}

#[derive(serde::Serialize)]
pub struct SupplierCategoryResponse {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&SupplierCategory> for SupplierCategoryResponse {
    fn from(category: &SupplierCategory) -> Self {
        Self {
            id: category.id,
            name: category.name.clone(),
            description: category.description.clone(),
            is_active: category.is_active,
            created_at: category.created_at.to_string(),
            updated_at: category.updated_at.to_string(),
        }
    }
}

#[derive(Deserialize)]
pub struct CreateProductSupplierRequest {
    pub product_id: Uuid,
    pub supplier_id: Uuid,
    pub lead_time_days: Option<i32>,
    pub min_order_quantity: Option<bigdecimal::BigDecimal>,
    pub preferred_price: Option<bigdecimal::BigDecimal>,
}

/// Ubah hubungan produk-supplier secara sebagian.
///
/// Field yang tidak dikirim memakai nilai lama. `preferred_price` yang
/// dikirim `null` akan dikosongkan.
#[derive(Deserialize)]
pub struct UpdateProductSupplierRequest {
    pub product_id: Option<Uuid>,
    pub supplier_id: Option<Uuid>,
    pub lead_time_days: Option<i32>,
    pub min_order_quantity: Option<bigdecimal::BigDecimal>,
    #[serde(default, deserialize_with = "double_option")]
    pub preferred_price: Option<Option<bigdecimal::BigDecimal>>,
    pub is_active: Option<bool>,
}

#[derive(Deserialize)]
pub struct CreateDirectGoodsReceiptRequest {
    pub supplier_id: Uuid,
    pub warehouse_id: Uuid,
    pub reference_number: String,
    pub received_by: Option<Uuid>,
    pub notes: Option<String>,
    pub items: Vec<DirectGoodsReceiptItemRequest>,
}

#[derive(Deserialize)]
pub struct DirectGoodsReceiptItemRequest {
    pub product_id: Uuid,
    pub quantity: bigdecimal::BigDecimal,
    pub unit_price: bigdecimal::BigDecimal,
}

#[derive(Deserialize)]
pub struct CreatePurchaseReturnRequest {
    pub purchase_invoice_id: Uuid,
    pub warehouse_id: Uuid,
    pub return_date: jiff::civil::Date,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
    pub items: Vec<CreatePurchaseReturnItemRequest>,
}

#[derive(Deserialize)]
pub struct CreatePurchaseReturnItemRequest {
    pub product_id: Uuid,
    pub quantity: bigdecimal::BigDecimal,
    pub unit_price: bigdecimal::BigDecimal,
}

#[derive(Deserialize)]
pub struct CalculatePlanningRequest {
    pub store_id: Option<Uuid>,
    pub date: Option<jiff::Timestamp>,
}

#[derive(Deserialize)]
pub struct UpdatePlanningRequest {
    pub order_qty: bigdecimal::BigDecimal,
}

#[derive(Deserialize)]
pub struct ApprovePlanningRequest {
    pub order_qty: Option<bigdecimal::BigDecimal>,
    pub user_id: Option<Uuid>,
}

#[derive(serde::Serialize)]
pub struct ProductSupplierResponse {
    pub id: Uuid,
    pub product_id: Uuid,
    pub supplier_id: Uuid,
    pub lead_time_days: i32,
    pub min_order_quantity: bigdecimal::BigDecimal,
    pub preferred_price: Option<bigdecimal::BigDecimal>,
    pub is_active: bool,
}

#[derive(Deserialize)]
pub struct CreatePurchaseOrderRequest {
    pub supplier_id: Uuid,
    pub reference_number: String,
    pub total_amount: bigdecimal::BigDecimal,
    pub tax_amount: Option<bigdecimal::BigDecimal>,
    pub discount_amount: Option<bigdecimal::BigDecimal>,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
    pub expected_delivery: Option<jiff::civil::Date>,
    pub warehouse_id: Option<Uuid>,
}

#[derive(serde::Serialize)]
pub struct PurchaseOrderResponse {
    pub id: Uuid,
    pub supplier_id: Uuid,
    pub reference_number: String,
    pub status: String,
    pub total_amount: bigdecimal::BigDecimal,
    pub tax_amount: bigdecimal::BigDecimal,
    pub discount_amount: bigdecimal::BigDecimal,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
    pub expected_delivery: Option<jiff::civil::Date>,
    pub warehouse_id: Option<Uuid>,
    pub notification_method: String,
    pub notification_status: String,
    pub sent_at: Option<jiff::Timestamp>,
}

impl From<&PurchaseOrder> for PurchaseOrderResponse {
    fn from(order: &PurchaseOrder) -> Self {
        Self {
            id: order.id,
            supplier_id: order.supplier_id,
            reference_number: order.reference_number.clone(),
            status: order.status.clone(),
            total_amount: order.total_amount.clone(),
            tax_amount: order.tax_amount.clone(),
            discount_amount: order.discount_amount.clone(),
            notes: order.notes.clone(),
            created_by: order.created_by,
            expected_delivery: order.expected_delivery,
            warehouse_id: order.warehouse_id,
            notification_method: order.notification_method.clone(),
            notification_status: order.notification_status.clone(),
            sent_at: order.sent_at,
        }
    }
}

#[derive(Deserialize)]
pub struct CreatePurchaseOrderItemRequest {
    pub purchase_order_id: Uuid,
    pub product_id: Uuid,
    pub quantity: bigdecimal::BigDecimal,
    pub unit_price: bigdecimal::BigDecimal,
    pub discount_percent: Option<bigdecimal::BigDecimal>,
    pub tax_rate: Option<bigdecimal::BigDecimal>,
    pub total_price: bigdecimal::BigDecimal,
}

#[derive(serde::Serialize)]
pub struct PurchaseOrderItemResponse {
    pub id: Uuid,
    pub purchase_order_id: Uuid,
    pub product_id: Uuid,
    pub quantity: bigdecimal::BigDecimal,
    pub unit_price: bigdecimal::BigDecimal,
    pub discount_percent: bigdecimal::BigDecimal,
    pub tax_rate: bigdecimal::BigDecimal,
    pub total_price: bigdecimal::BigDecimal,
    pub received_quantity: bigdecimal::BigDecimal,
    pub remaining_quantity: bigdecimal::BigDecimal,
}

/// Kuantitas selalu tiga angka desimal, sesuai aturan keras angka.
fn quantity(value: &bigdecimal::BigDecimal) -> bigdecimal::BigDecimal {
    value.with_scale(3)
}

impl From<&PurchaseOrderItem> for PurchaseOrderItemResponse {
    fn from(item: &PurchaseOrderItem) -> Self {
        let remaining = (item.quantity.clone() - item.received_quantity.clone())
            .max(bigdecimal::BigDecimal::from(0));
        Self {
            id: item.id,
            purchase_order_id: item.purchase_order_id,
            product_id: item.product_id,
            quantity: quantity(&item.quantity),
            unit_price: item.unit_price.clone(),
            discount_percent: item.discount_percent.clone(),
            tax_rate: item.tax_rate.clone(),
            total_price: item.total_price.clone(),
            received_quantity: quantity(&item.received_quantity),
            remaining_quantity: quantity(&remaining),
        }
    }
}

#[derive(Deserialize)]
pub struct CreateGoodsReceiptRequest {
    pub purchase_order_id: Uuid,
    pub reference_number: String,
    pub warehouse_id: Uuid,
    pub received_by: Option<Uuid>,
    pub notes: Option<String>,
}

#[derive(serde::Serialize)]
pub struct GoodsReceiptResponse {
    pub id: Uuid,
    pub purchase_order_id: Option<Uuid>,
    pub reference_number: String,
    pub warehouse_id: Uuid,
    pub received_by: Option<Uuid>,
    pub status: String,
    pub notes: Option<String>,
    pub received_at: Option<jiff::Timestamp>,
    pub is_over_received_override: bool,
    pub override_approved_by: Option<Uuid>,
}

/// Body `POST /api/v1/purchasing/goods-receipts/{id}/approve-over-receive`.
#[derive(Deserialize)]
pub struct ApproveOverReceiveRequest {
    pub approver_id: Uuid,
    pub pin: String,
}

impl From<&GoodsReceipt> for GoodsReceiptResponse {
    fn from(receipt: &GoodsReceipt) -> Self {
        Self {
            id: receipt.id,
            purchase_order_id: receipt.purchase_order_id,
            reference_number: receipt.reference_number.clone(),
            warehouse_id: receipt.warehouse_id,
            received_by: receipt.received_by,
            status: receipt.status.clone(),
            notes: receipt.notes.clone(),
            received_at: receipt.received_at,
            is_over_received_override: receipt.is_over_received_override,
            override_approved_by: receipt.override_approved_by,
        }
    }
}

#[derive(Deserialize)]
pub struct CreateGoodsReceiptItemRequest {
    pub goods_receipt_id: Uuid,
    pub purchase_order_item_id: Option<Uuid>,
    pub product_id: Uuid,
    pub quantity: bigdecimal::BigDecimal,
    #[serde(default)]
    pub rejected_quantity: bigdecimal::BigDecimal,
    pub unit_price: bigdecimal::BigDecimal,
    pub total_price: bigdecimal::BigDecimal,
    pub reject_reason: Option<String>,
}

#[derive(serde::Serialize)]
pub struct GoodsReceiptItemResponse {
    pub id: Uuid,
    pub goods_receipt_id: Uuid,
    pub purchase_order_item_id: Option<Uuid>,
    pub product_id: Uuid,
    pub quantity: bigdecimal::BigDecimal,
    pub rejected_quantity: bigdecimal::BigDecimal,
    pub received_quantity: bigdecimal::BigDecimal,
    pub unit_price: bigdecimal::BigDecimal,
    pub total_price: bigdecimal::BigDecimal,
    pub reject_reason: Option<String>,
}

impl From<&GoodsReceiptItem> for GoodsReceiptItemResponse {
    fn from(item: &GoodsReceiptItem) -> Self {
        Self {
            id: item.id,
            goods_receipt_id: item.goods_receipt_id,
            purchase_order_item_id: item.purchase_order_item_id,
            product_id: item.product_id,
            quantity: quantity(&item.quantity),
            rejected_quantity: quantity(&item.rejected_quantity),
            received_quantity: quantity(&item.received_quantity()),
            unit_price: item.unit_price.clone(),
            total_price: item.total_price.clone(),
            reject_reason: item.reject_reason.clone(),
        }
    }
}

#[derive(Deserialize)]
pub struct CreatePurchaseInvoiceRequest {
    pub purchase_order_id: Option<Uuid>,
    pub supplier_id: Uuid,
    pub invoice_number: String,
    pub issue_date: jiff::civil::Date,
    pub due_date: Option<jiff::civil::Date>,
    pub total_amount: bigdecimal::BigDecimal,
    pub tax_amount: Option<bigdecimal::BigDecimal>,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
}

#[derive(serde::Serialize)]
pub struct PurchaseInvoiceResponse {
    pub id: Uuid,
    pub purchase_order_id: Option<Uuid>,
    pub supplier_id: Uuid,
    pub invoice_number: String,
    pub issue_date: jiff::civil::Date,
    pub due_date: Option<jiff::civil::Date>,
    pub status: String,
    pub total_amount: bigdecimal::BigDecimal,
    pub tax_amount: bigdecimal::BigDecimal,
    pub paid_amount: bigdecimal::BigDecimal,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
    pub paid_at: Option<jiff::Timestamp>,
}

#[derive(Deserialize)]
pub struct PayPurchaseInvoiceRequest {
    pub amount: Option<bigdecimal::BigDecimal>,
}

#[derive(Deserialize)]
pub struct PurchaseInvoiceAllocationRequest {
    pub invoice_id: Uuid,
    pub amount: bigdecimal::BigDecimal,
}

#[derive(Deserialize)]
pub struct AllocatePurchaseInvoicesRequest {
    pub allocations: Vec<PurchaseInvoiceAllocationRequest>,
}

impl From<&PurchaseInvoice> for PurchaseInvoiceResponse {
    fn from(invoice: &PurchaseInvoice) -> Self {
        Self {
            id: invoice.id,
            purchase_order_id: invoice.purchase_order_id,
            supplier_id: invoice.supplier_id,
            invoice_number: invoice.invoice_number.clone(),
            issue_date: invoice.issue_date,
            due_date: invoice.due_date,
            status: invoice.status.clone(),
            total_amount: invoice.total_amount.clone(),
            tax_amount: invoice.tax_amount.clone(),
            paid_amount: invoice.paid_amount.clone(),
            notes: invoice.notes.clone(),
            created_by: invoice.created_by,
            paid_at: invoice.paid_at,
        }
    }
}

#[derive(Deserialize)]
pub struct CreatePurchaseInvoiceItemRequest {
    pub purchase_invoice_id: Uuid,
    pub product_id: Uuid,
    pub quantity: bigdecimal::BigDecimal,
    pub unit_price: bigdecimal::BigDecimal,
    pub total_price: bigdecimal::BigDecimal,
}

#[derive(serde::Serialize)]
pub struct PurchaseInvoiceItemResponse {
    pub id: Uuid,
    pub purchase_invoice_id: Uuid,
    pub product_id: Uuid,
    pub quantity: bigdecimal::BigDecimal,
    pub unit_price: bigdecimal::BigDecimal,
    pub total_price: bigdecimal::BigDecimal,
}

impl From<&PurchaseInvoiceItem> for PurchaseInvoiceItemResponse {
    fn from(item: &PurchaseInvoiceItem) -> Self {
        Self {
            id: item.id,
            purchase_invoice_id: item.purchase_invoice_id,
            product_id: item.product_id,
            quantity: quantity(&item.quantity),
            unit_price: item.unit_price.clone(),
            total_price: item.total_price.clone(),
        }
    }
}

/// Satu bucket umur hutang.
#[derive(serde::Serialize)]
pub struct ApAgingBucketResponse {
    pub bucket: String,
    pub total_amount: bigdecimal::BigDecimal,
}

/// Laporan aging hutang supplier.
#[derive(serde::Serialize)]
pub struct ApAgingResponse {
    pub as_of: jiff::civil::Date,
    pub buckets: Vec<ApAgingBucketResponse>,
}

impl From<&ProductSupplier> for ProductSupplierResponse {
    fn from(item: &ProductSupplier) -> Self {
        Self {
            id: item.id,
            product_id: item.product_id,
            supplier_id: item.supplier_id,
            lead_time_days: item.lead_time_days,
            min_order_quantity: quantity(&item.min_order_quantity),
            preferred_price: item.preferred_price.clone(),
            is_active: item.is_active,
        }
    }
}
