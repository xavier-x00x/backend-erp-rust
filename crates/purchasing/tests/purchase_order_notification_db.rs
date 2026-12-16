//! Test alur notifikasi PO: persetujuan memicu PDF dan pengiriman email/WA.

use bigdecimal::BigDecimal;
use jiff::civil::Date;
use purchasing::{
    cqrs::commands::approve_purchase_order::{
        ApprovePurchaseOrderCommand, ApprovePurchaseOrderHandler,
    },
    domain::{
        purchase_order::{PurchaseOrder, STATUS_APPROVED},
        purchase_order_item::PurchaseOrderItem,
    },
    infrastructure::{
        repositories::{
            purchase_order_item_repository::SqlxPurchaseOrderItemRepository,
            purchase_order_repository::SqlxPurchaseOrderRepository,
        },
        services::PurchaseOrderNotificationService,
    },
    ports::{
        notification::{EmailClient, WhatsAppClient},
        purchase_order_item_repository::PurchaseOrderItemRepository,
        purchase_order_repository::PurchaseOrderRepository,
    },
};
use shared::error::AppError;
use sqlx::MySqlPool;
use std::str::FromStr;
use std::sync::Mutex;
use system::infrastructure::JasperPdfGenerator;
use uuid::Uuid;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL)
        .await
        .expect("database noto_test harus bisa diakses")
}

async fn reset_all(pool: &MySqlPool) {
    let mut conn = pool.acquire().await.expect("koneksi harus tersedia");
    sqlx::query("SET FOREIGN_KEY_CHECKS = 0")
        .execute(&mut *conn)
        .await
        .expect("matikan FK sementara");
    for statement in [
        "DELETE FROM purchase_order_items WHERE purchase_order_id IN \
         (SELECT id FROM purchase_orders WHERE reference_number LIKE 'PO-NOTIF%')",
        "DELETE FROM purchase_orders WHERE reference_number LIKE 'PO-NOTIF%'",
        "DELETE FROM product_suppliers WHERE product_id IN \
         (SELECT id FROM products WHERE sku LIKE 'SKU-NOTIF%')",
        "DELETE FROM products WHERE sku LIKE 'SKU-NOTIF%'",
        "DELETE FROM suppliers WHERE code LIKE 'SUP-NOTIF%'",
    ] {
        sqlx::query(statement)
            .execute(&mut *conn)
            .await
            .expect("reset tabel notifikasi PO");
    }
    sqlx::query("SET FOREIGN_KEY_CHECKS = 1")
        .execute(&mut *conn)
        .await
        .expect("aktifkan FK");
}

struct SentEmail {
    to: String,
    subject: String,
    body: String,
    attachment: Vec<u8>,
    filename: String,
}

#[derive(Default)]
struct FakeEmailClient {
    fail: bool,
    attempts: Mutex<usize>,
    sent: Mutex<Vec<SentEmail>>,
}

#[async_trait::async_trait]
impl EmailClient for FakeEmailClient {
    async fn send_email_with_attachment(
        &self,
        to: &str,
        subject: &str,
        body: &str,
        attachment: &[u8],
        filename: &str,
    ) -> Result<(), AppError> {
        *self.attempts.lock().expect("mutex") += 1;
        if self.fail {
            return Err(AppError::validation("email gagal dikirim"));
        }
        self.sent.lock().expect("mutex").push(SentEmail {
            to: to.to_string(),
            subject: subject.to_string(),
            body: body.to_string(),
            attachment: attachment.to_vec(),
            filename: filename.to_string(),
        });
        Ok(())
    }
}

#[derive(Default)]
struct FakeWhatsAppClient {
    sent: Mutex<Vec<(String, String)>>,
}

#[async_trait::async_trait]
impl WhatsAppClient for FakeWhatsAppClient {
    async fn send_whatsapp(&self, phone: &str, message: &str) -> Result<(), AppError> {
        self.sent
            .lock()
            .expect("mutex")
            .push((phone.to_string(), message.to_string()));
        Ok(())
    }
}

struct Seed {
    supplier_id: Uuid,
    product_id: Uuid,
}

async fn seed_master(pool: &MySqlPool) -> Seed {
    let supplier_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO suppliers (id, name, code, email, phone, address) \
         VALUES (?, 'PT Notif', 'SUP-NOTIF-1', 'notif@example.com', '+62812', 'Jl. Notif')",
    )
    .bind(supplier_id.to_string())
    .execute(pool)
    .await
    .expect("seed supplier");

    let product_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO products (id, sku, name, price, is_active) \
         VALUES (?, 'SKU-NOTIF-1', 'Produk Notif', 15000.00, TRUE)",
    )
    .bind(product_id.to_string())
    .execute(pool)
    .await
    .expect("seed produk");

    Seed {
        supplier_id,
        product_id,
    }
}

async fn create_po(pool: &MySqlPool, seed: &Seed, reference: &str) -> PurchaseOrder {
    let money = |value: &str| BigDecimal::from_str(value).expect("angka valid");
    let order = PurchaseOrder::new(
        seed.supplier_id,
        reference,
        money("30000.00"),
        money("0.00"),
        money("0.00"),
        Some("Kirim cepat".to_string()),
        None,
        Some(Date::new(2026, 8, 20).expect("tanggal valid")),
        None,
    )
    .expect("PO valid");

    let repo = SqlxPurchaseOrderRepository::new(pool.clone());
    repo.create(&order).await.expect("simpan PO");

    let item = PurchaseOrderItem::new(
        order.id,
        seed.product_id,
        money("2"),
        money("15000.00"),
        money("0"),
        money("0"),
        money("30000.00"),
    )
    .expect("item valid");
    let item_repo = SqlxPurchaseOrderItemRepository::new(pool.clone());
    item_repo.create(&item).await.expect("simpan item PO");

    order
}

#[tokio::test]
#[serial_test::serial]
async fn approve_po_mengirim_pdf_lewat_email() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let seed = seed_master(&pool).await;
    let order = create_po(&pool, &seed, "PO-NOTIF-1").await;

    let repo = SqlxPurchaseOrderRepository::new(pool.clone());
    let pdf_generator = JasperPdfGenerator::new();
    let email = FakeEmailClient::default();
    let wa = FakeWhatsAppClient::default();
    let service = PurchaseOrderNotificationService::new(&repo, &pdf_generator, &wa, &email);
    let handler = ApprovePurchaseOrderHandler::new(&repo, Some(&service));

    let approved = handler
        .handle(ApprovePurchaseOrderCommand { id: order.id })
        .await
        .expect("approve berhasil");

    assert_eq!(approved.status, STATUS_APPROVED);
    assert_eq!(approved.notification_status, "SENT");
    assert!(approved.sent_at.is_some());

    {
        let sent = email.sent.lock().expect("mutex");
        assert_eq!(sent.len(), 1, "email terkirim sekali");
        let mail = &sent[0];
        assert_eq!(mail.to, "notif@example.com");
        assert_eq!(mail.subject, "Purchase Order PO-NOTIF-1");
        assert_eq!(mail.filename, "PO-NOTIF-1.pdf");
        assert!(mail.body.contains("PO-NOTIF-1"));
        assert!(mail.attachment.starts_with(b"%PDF"), "lampiran berupa PDF");
        let pdf_text = String::from_utf8_lossy(&mail.attachment);
        assert!(pdf_text.contains("PO-NOTIF-1"));
        assert!(pdf_text.contains("Produk Notif"));
        assert!(pdf_text.contains("30.000"));
        assert!(pdf_text.contains("Kirim cepat"));
        assert!(pdf_text.contains("20 August 2026"));
        assert!(wa.sent.lock().expect("mutex").is_empty());
    }

    let (status, sent_at_ada): (String, bool) = sqlx::query_as(
        "SELECT notification_status, sent_at IS NOT NULL FROM purchase_orders WHERE id = ?",
    )
    .bind(order.id.to_string())
    .fetch_one(&pool)
    .await
    .expect("baca status notifikasi");
    assert_eq!(status, "SENT");
    assert!(sent_at_ada);
}

#[tokio::test]
#[serial_test::serial]
async fn email_gagal_menandai_notifikasi_failed() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let seed = seed_master(&pool).await;
    let order = create_po(&pool, &seed, "PO-NOTIF-2").await;

    let repo = SqlxPurchaseOrderRepository::new(pool.clone());
    let pdf_generator = JasperPdfGenerator::new();
    let email = FakeEmailClient {
        fail: true,
        ..Default::default()
    };
    let wa = FakeWhatsAppClient::default();
    let service = PurchaseOrderNotificationService::new(&repo, &pdf_generator, &wa, &email);
    let handler = ApprovePurchaseOrderHandler::new(&repo, Some(&service));

    let approved = handler
        .handle(ApprovePurchaseOrderCommand { id: order.id })
        .await
        .expect("approve tetap berhasil walau notifikasi gagal");

    assert_eq!(approved.status, STATUS_APPROVED);
    assert_eq!(approved.notification_status, "FAILED");
    assert_eq!(*email.attempts.lock().expect("mutex"), 1);

    let (status, sent_at_ada): (String, bool) = sqlx::query_as(
        "SELECT notification_status, sent_at IS NOT NULL FROM purchase_orders WHERE id = ?",
    )
    .bind(order.id.to_string())
    .fetch_one(&pool)
    .await
    .expect("baca status notifikasi");
    assert_eq!(status, "FAILED");
    assert!(!sent_at_ada);
}

#[tokio::test]
#[serial_test::serial]
async fn approve_po_metode_whatsapp_mengirim_pesan() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let seed = seed_master(&pool).await;
    let order = create_po(&pool, &seed, "PO-NOTIF-3").await;
    sqlx::query("UPDATE purchase_orders SET notification_method = 'WHATSAPP' WHERE id = ?")
        .bind(order.id.to_string())
        .execute(&pool)
        .await
        .expect("ubah metode notifikasi");

    let repo = SqlxPurchaseOrderRepository::new(pool.clone());
    let pdf_generator = JasperPdfGenerator::new();
    let email = FakeEmailClient::default();
    let wa = FakeWhatsAppClient::default();
    let service = PurchaseOrderNotificationService::new(&repo, &pdf_generator, &wa, &email);
    let handler = ApprovePurchaseOrderHandler::new(&repo, Some(&service));

    let approved = handler
        .handle(ApprovePurchaseOrderCommand { id: order.id })
        .await
        .expect("approve berhasil");

    assert_eq!(approved.notification_status, "SENT");
    assert!(email.sent.lock().expect("mutex").is_empty());
    let sent = wa.sent.lock().expect("mutex");
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].0, "+62812");
    assert!(sent[0].1.contains("PO-NOTIF-3"));
}
