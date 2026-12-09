use crate::domain::{
    goods_receipt::GoodsReceipt, goods_receipt_item::GoodsReceiptItem,
    product_supplier::ProductSupplier, purchase_invoice::PurchaseInvoice,
    purchase_invoice_item::PurchaseInvoiceItem, purchase_order::PurchaseOrder,
    purchase_order_item::PurchaseOrderItem, supplier::Supplier,
};
use crate::infrastructure::models::{
    GoodsReceiptItemRow, GoodsReceiptRow, ProductSupplierRow, PurchaseInvoiceItemRow,
    PurchaseInvoiceRow, PurchaseOrderItemRow, PurchaseOrderRow, SupplierRow,
};
use shared::{
    error::AppError,
    time_conv::{sql_to_date, sql_to_ts},
};
use uuid::Uuid;

fn parse_uuid(value: &str, label: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(value).map_err(|_| AppError::Internal(anyhow::anyhow!("{label} tidak valid")))
}

impl TryFrom<SupplierRow> for Supplier {
    type Error = AppError;
    fn try_from(row: SupplierRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: parse_uuid(&row.id, "id supplier")?,
            code: row.code,
            name: row.name,
            contact_person: row.contact_person,
            email: row.email,
            phone: row.phone,
            address: row.address,
            is_active: row.is_active,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

impl TryFrom<ProductSupplierRow> for ProductSupplier {
    type Error = AppError;
    fn try_from(row: ProductSupplierRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: parse_uuid(&row.id, "id product supplier")?,
            product_id: parse_uuid(&row.product_id, "product id")?,
            supplier_id: parse_uuid(&row.supplier_id, "supplier id")?,
            lead_time_days: row.lead_time_days,
            min_order_quantity: row.min_order_quantity,
            preferred_price: row.preferred_price,
            is_active: row.is_active,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

impl TryFrom<GoodsReceiptRow> for GoodsReceipt {
    type Error = AppError;
    fn try_from(row: GoodsReceiptRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: parse_uuid(&row.id, "id penerimaan barang")?,
            purchase_order_id: parse_uuid(&row.purchase_order_id, "purchase order id")?,
            reference_number: row.reference_number,
            warehouse_id: parse_uuid(&row.warehouse_id, "warehouse id")?,
            received_by: row
                .received_by
                .map(|value| parse_uuid(&value, "received_by"))
                .transpose()?,
            status: row.status,
            notes: row.notes,
            received_at: row.received_at.map(sql_to_ts).transpose()?,
            created_at: sql_to_ts(row.created_at)?,
            is_over_received_override: row.is_over_received_override,
            override_approved_by: row
                .override_approved_by_id
                .map(|value| parse_uuid(&value, "override_approved_by"))
                .transpose()?,
        })
    }
}

impl TryFrom<GoodsReceiptItemRow> for GoodsReceiptItem {
    type Error = AppError;
    fn try_from(row: GoodsReceiptItemRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: parse_uuid(&row.id, "id baris penerimaan barang")?,
            goods_receipt_id: parse_uuid(&row.goods_receipt_id, "penerimaan barang id")?,
            purchase_order_item_id: row
                .purchase_order_item_id
                .map(|value| parse_uuid(&value, "purchase order item id"))
                .transpose()?,
            product_id: parse_uuid(&row.product_id, "product id")?,
            quantity: row.quantity,
            rejected_quantity: row.rejected_quantity,
            unit_price: row.unit_price,
            total_price: row.total_price,
            reject_reason: row.reject_reason,
        })
    }
}

impl TryFrom<PurchaseInvoiceRow> for PurchaseInvoice {
    type Error = AppError;
    fn try_from(row: PurchaseInvoiceRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: parse_uuid(&row.id, "id tagihan supplier")?,
            purchase_order_id: row
                .purchase_order_id
                .map(|value| parse_uuid(&value, "purchase order id"))
                .transpose()?,
            supplier_id: parse_uuid(&row.supplier_id, "supplier id")?,
            invoice_number: row.invoice_number,
            issue_date: sql_to_date(row.issue_date)?,
            due_date: row.due_date.map(sql_to_date).transpose()?,
            status: row.status,
            total_amount: row.total_amount,
            tax_amount: row.tax_amount,
            paid_amount: row.paid_amount,
            notes: row.notes,
            created_by: row
                .created_by
                .map(|value| parse_uuid(&value, "created_by"))
                .transpose()?,
            paid_at: row.paid_at.map(sql_to_ts).transpose()?,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

impl TryFrom<PurchaseInvoiceItemRow> for PurchaseInvoiceItem {
    type Error = AppError;
    fn try_from(row: PurchaseInvoiceItemRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: parse_uuid(&row.id, "id baris tagihan supplier")?,
            purchase_invoice_id: parse_uuid(&row.purchase_invoice_id, "tagihan supplier id")?,
            product_id: parse_uuid(&row.product_id, "product id")?,
            quantity: row.quantity,
            unit_price: row.unit_price,
            total_price: row.total_price,
        })
    }
}

impl TryFrom<PurchaseOrderRow> for PurchaseOrder {
    type Error = AppError;
    fn try_from(row: PurchaseOrderRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: parse_uuid(&row.id, "id purchase order")?,
            supplier_id: parse_uuid(&row.supplier_id, "supplier id")?,
            reference_number: row.reference_number,
            status: row.status,
            total_amount: row.total_amount,
            tax_amount: row.tax_amount,
            discount_amount: row.discount_amount,
            notes: row.notes,
            created_by: row
                .created_by
                .map(|value| parse_uuid(&value, "created_by"))
                .transpose()?,
            expected_delivery: row.expected_delivery.map(sql_to_date).transpose()?,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

impl TryFrom<PurchaseOrderItemRow> for PurchaseOrderItem {
    type Error = AppError;
    fn try_from(row: PurchaseOrderItemRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: parse_uuid(&row.id, "id purchase order item")?,
            purchase_order_id: parse_uuid(&row.purchase_order_id, "purchase order id")?,
            product_id: parse_uuid(&row.product_id, "product id")?,
            quantity: row.quantity,
            unit_price: row.unit_price,
            discount_percent: row.discount_percent,
            tax_rate: row.tax_rate,
            total_price: row.total_price,
            received_quantity: row.received_quantity,
        })
    }
}
