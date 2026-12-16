//! Layanan notifikasi purchase order: rakit PDF PO lalu kirim lewat email atau
//! WhatsApp, mengikuti `notification_service.go` di Go.

use crate::{
    domain::purchase_order::{
        NOTIFICATION_METHOD_EMAIL, NOTIFICATION_METHOD_WHATSAPP, NOTIFICATION_STATUS_PENDING,
    },
    ports::{
        notification::{EmailClient, NotificationService, WhatsAppClient},
        purchase_order_repository::{PurchaseOrderNotificationData, PurchaseOrderRepository},
    },
};
use jiff::Timestamp;
use serde_json::{Map, Value, json};
use shared::error::AppError;
use system::ports::pdf_generator::{PdfGenerator, ReportRow};
use uuid::Uuid;

/// Path template bawaan, sama dengan Go.
pub const DEFAULT_TEMPLATE_PATH: &str = "templates/PO_Template.jrxml";

/// Pengirim WhatsApp yang hanya mencatat ke log.
#[derive(Debug, Default, Clone, Copy)]
pub struct LogWhatsAppClient;

#[async_trait::async_trait]
impl WhatsAppClient for LogWhatsAppClient {
    async fn send_whatsapp(&self, phone: &str, message: &str) -> Result<(), AppError> {
        tracing::info!(phone = %phone, "notifikasi WhatsApp PO: {message}");
        Ok(())
    }
}

/// Pengirim email yang hanya mencatat ke log.
#[derive(Debug, Default, Clone, Copy)]
pub struct LogEmailClient;

#[async_trait::async_trait]
impl EmailClient for LogEmailClient {
    async fn send_email_with_attachment(
        &self,
        to: &str,
        subject: &str,
        body: &str,
        attachment: &[u8],
        filename: &str,
    ) -> Result<(), AppError> {
        tracing::info!(
            to = %to,
            subject = %subject,
            filename = %filename,
            bytes = attachment.len(),
            "notifikasi email PO: {body}"
        );
        Ok(())
    }
}

/// Layanan notifikasi PO.
pub struct PurchaseOrderNotificationService<'a> {
    repo: &'a dyn PurchaseOrderRepository,
    pdf_generator: &'a dyn PdfGenerator,
    wa_client: &'a dyn WhatsAppClient,
    email_client: &'a dyn EmailClient,
    template_path: String,
}

impl<'a> PurchaseOrderNotificationService<'a> {
    pub fn new(
        repo: &'a dyn PurchaseOrderRepository,
        pdf_generator: &'a dyn PdfGenerator,
        wa_client: &'a dyn WhatsAppClient,
        email_client: &'a dyn EmailClient,
    ) -> Self {
        Self {
            repo,
            pdf_generator,
            wa_client,
            email_client,
            template_path: DEFAULT_TEMPLATE_PATH.to_string(),
        }
    }

    pub fn with_template_path(mut self, template_path: impl Into<String>) -> Self {
        self.template_path = template_path.into();
        self
    }

    async fn process_one(&self, po_id: Uuid) -> Result<(), AppError> {
        let Some(data) = self.repo.find_notification_data(po_id).await? else {
            return Err(AppError::not_found("purchase order tidak ditemukan"));
        };
        let mut order = data.order.clone();
        if order.notification_status != NOTIFICATION_STATUS_PENDING
            && !order.notification_status.is_empty()
        {
            return Ok(());
        }

        let method = order.notification_method.to_ascii_uppercase();
        let mut pdf_bytes = Vec::new();
        if method == NOTIFICATION_METHOD_EMAIL {
            let report = convert_po_to_report_data(&data);
            pdf_bytes = self.pdf_generator.generate_from_template(
                &self.template_path,
                &report,
                &Map::new(),
            )?;
        }

        let message = build_message(&order.reference_number);
        if method == NOTIFICATION_METHOD_WHATSAPP
            && let Some(phone) = data
                .supplier_phone
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
        {
            self.wa_client.send_whatsapp(phone, &message).await?;
        } else if method == NOTIFICATION_METHOD_EMAIL
            && let Some(email) = data
                .supplier_email
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
        {
            let subject = format!("Purchase Order {}", order.reference_number);
            let filename = format!("{}.pdf", order.reference_number);
            self.email_client
                .send_email_with_attachment(email, &subject, &message, &pdf_bytes, &filename)
                .await?;
        }

        order.mark_notification_sent(Timestamp::now());
        self.repo.update_notification(&order).await?;
        Ok(())
    }

    async fn mark_failed(&self, po_id: Uuid) {
        let Ok(Some(mut order)) = self.repo.find_by_id(po_id).await else {
            return;
        };
        order.mark_notification_failed(Timestamp::now());
        if let Err(err) = self.repo.update_notification(&order).await {
            tracing::warn!(po_id = %po_id, error = %err, "gagal menandai notifikasi PO FAILED");
        }
    }
}

#[async_trait::async_trait]
impl NotificationService for PurchaseOrderNotificationService<'_> {
    async fn queue_notification(&self, po_id: Uuid) -> Result<(), AppError> {
        if let Err(err) = self.process_one(po_id).await {
            self.mark_failed(po_id).await;
            return Err(err);
        }
        Ok(())
    }
}

/// Pesan ringkas PO untuk WhatsApp/email.
pub fn build_message(po_number: &str) -> String {
    format!(
        "Yth. Rekan Supplier,\n\nPurchase Order No. {po_number} telah disetujui.\nMohon dapat diproses dan dipersiapkan pengiriman barang sesuai jadwal.\n\nTerima kasih."
    )
}

/// Susun data baris untuk template `PO_Template.jrxml`, sama seperti
/// `ConvertPOToReportData` di Go.
pub fn convert_po_to_report_data(data: &PurchaseOrderNotificationData) -> Vec<ReportRow> {
    let order = &data.order;
    let no = Value::String(order.reference_number.clone());
    let tanggal = Value::String(format_timestamp_date(order.created_at));
    let supplier = Value::String(data.supplier_name.clone());
    let alamat = text_value(data.supplier_address.as_deref());
    let telp = text_value(data.supplier_phone.as_deref());
    let email = text_value(data.supplier_email.as_deref());
    let store = Value::String(String::new());
    let store_address = Value::Null;
    let expected_delivery = match order.expected_delivery {
        Some(date) => Value::String(format_date(date)),
        None => Value::Null,
    };
    let approved_by = text_value(data.approved_by_name.as_deref());
    let notes = text_value(order.notes.as_deref());
    let subtotal = Value::String(order.total_amount.to_string());
    let diskon = Value::String(order.discount_amount.to_string());
    let ppn = Value::String(order.tax_amount.to_string());
    let grandtotal = Value::String(order.total_amount.to_string());
    let payment_terms = json!(0);
    let payment_mode = Value::String(String::new());

    let mut rows = Vec::new();
    if data.items.is_empty() {
        rows.push(report_row(
            &no,
            &tanggal,
            &supplier,
            &alamat,
            &telp,
            &email,
            &store,
            &store_address,
            &expected_delivery,
            "",
            &json!(0),
            &json!(0),
            &json!(0),
            "",
            &subtotal,
            &diskon,
            &ppn,
            &grandtotal,
            &payment_terms,
            &payment_mode,
            &approved_by,
            &notes,
            1,
        ));
    } else {
        for (index, item) in data.items.iter().enumerate() {
            rows.push(report_row(
                &no,
                &tanggal,
                &supplier,
                &alamat,
                &telp,
                &email,
                &store,
                &store_address,
                &expected_delivery,
                &item.product_name,
                &json!(item.quantity.to_string()),
                &json!(item.unit_price.to_string()),
                &json!(item.total_price.to_string()),
                "",
                &subtotal,
                &diskon,
                &ppn,
                &grandtotal,
                &payment_terms,
                &payment_mode,
                &approved_by,
                &notes,
                index + 1,
            ));
        }
    }
    rows
}

#[allow(clippy::too_many_arguments)]
fn report_row(
    no: &Value,
    tanggal: &Value,
    supplier: &Value,
    alamat: &Value,
    telp: &Value,
    email: &Value,
    store: &Value,
    store_address: &Value,
    expected_delivery: &Value,
    nama_item: &str,
    qty: &Value,
    harga: &Value,
    total: &Value,
    sat: &str,
    subtotal: &Value,
    diskon: &Value,
    ppn: &Value,
    grandtotal: &Value,
    payment_terms: &Value,
    payment_mode: &Value,
    approved_by: &Value,
    notes: &Value,
    row_num: usize,
) -> ReportRow {
    let mut row = ReportRow::new();
    row.insert("no".into(), no.clone());
    row.insert("tanggal".into(), tanggal.clone());
    row.insert("supplier".into(), supplier.clone());
    row.insert("alamat".into(), alamat.clone());
    row.insert("telp".into(), telp.clone());
    row.insert("email".into(), email.clone());
    row.insert("store".into(), store.clone());
    row.insert("store_address".into(), store_address.clone());
    row.insert("expected_delivery".into(), expected_delivery.clone());
    row.insert("namaItem".into(), Value::String(nama_item.to_string()));
    row.insert("qty".into(), qty.clone());
    row.insert("harga".into(), harga.clone());
    row.insert("total".into(), total.clone());
    row.insert("sat".into(), Value::String(sat.to_string()));
    row.insert("subtotal".into(), subtotal.clone());
    row.insert("diskon".into(), diskon.clone());
    row.insert("ppn".into(), ppn.clone());
    row.insert("grandtotal".into(), grandtotal.clone());
    row.insert("paymentTerms".into(), payment_terms.clone());
    row.insert("paymentMode".into(), payment_mode.clone());
    row.insert("approvedBy".into(), approved_by.clone());
    row.insert("notes".into(), notes.clone());
    row.insert("rowNum".into(), json!(row_num));
    row
}

fn text_value(value: Option<&str>) -> Value {
    match value.map(str::trim).filter(|text| !text.is_empty()) {
        Some(text) => Value::String(text.to_string()),
        None => Value::Null,
    }
}

fn format_date(date: jiff::civil::Date) -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let month = MONTHS
        .get((date.month() as usize).saturating_sub(1))
        .copied()
        .unwrap_or("");
    format!("{:02} {month} {}", date.day(), date.year())
}

fn format_timestamp_date(ts: Timestamp) -> String {
    match ts.in_tz("UTC") {
        Ok(zoned) => format_date(zoned.date()),
        Err(_) => String::new(),
    }
}
