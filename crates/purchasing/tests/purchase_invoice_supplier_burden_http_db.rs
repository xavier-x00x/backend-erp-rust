//! Test alur penyelesaian beban promo supplier saat bayar tagihan.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use purchasing::presentation::routes::router;
use serde_json::{Value, json};
use serial_test::serial;
use shared::{config::Config, state::AppState};
use sqlx::MySqlPool;
use tower::ServiceExt;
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
        "DELETE FROM sales_item_promotions",
        "DELETE FROM promotions",
        "DELETE FROM purchase_invoice_items WHERE purchase_invoice_id IN (SELECT id FROM purchase_invoices WHERE invoice_number LIKE 'BURDEN-%')",
        "DELETE FROM purchase_invoices WHERE invoice_number LIKE 'BURDEN-%'",
        "DELETE FROM suppliers WHERE code LIKE 'SUP-BURDEN%'",
        "DELETE FROM journal_entry_lines WHERE journal_entry_id IN (SELECT id FROM journal_entries WHERE reference_number LIKE 'BURDEN-%')",
        "DELETE FROM journal_entries WHERE reference_number LIKE 'BURDEN-%'",
    ] {
        sqlx::query(statement)
            .execute(&mut *conn)
            .await
            .expect("reset tabel burden");
    }
    sqlx::query("SET FOREIGN_KEY_CHECKS = 1")
        .execute(&mut *conn)
        .await
        .expect("aktifkan FK");
}

fn config() -> Config {
    Config {
        app_port: 0,
        database_url: TEST_DATABASE_URL.to_string(),
        jwt_secret: "rahasia-uji-minimal-32-karakter-ya".to_string(),
        jwt_expiry_seconds: 3600,
        smtp: None,
    }
}

async fn send(app: &Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let builder = Request::builder().method(method).uri(uri);
    let req = match body {
        Some(body) => builder
            .header("content-type", "application/json")
            .body(Body::from(body.to_string())),
        None => builder.body(Body::empty()),
    }
    .expect("request valid");

    let res = app.clone().oneshot(req).await.expect("handler berjalan");
    let status = res.status();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .expect("body terbaca");

    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// Seed beban promo supplier yang belum diselesaikan untuk supplier tertentu.
async fn seed_burden(pool: &MySqlPool, supplier_id: Uuid, burden: &str) {
    let mut conn = pool.acquire().await.expect("conn");
    sqlx::query("SET FOREIGN_KEY_CHECKS = 0")
        .execute(&mut *conn)
        .await
        .expect("matikan FK");
    let promotion_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotions (id, code, name, type, value, start_date, end_date, is_active, sponsor_supplier_id, supplier_funding_pct) \
         VALUES (?, ?, 'Promo Burden', 'percentage', 0, '2026-01-01 00:00:00', '2026-12-31 23:59:59', TRUE, ?, 100.00)",
    )
    .bind(promotion_id.to_string())
    .bind(format!("PROMO-BURDEN-{}", promotion_id))
    .bind(supplier_id.to_string())
    .execute(&mut *conn)
    .await
    .expect("seed promo burden");

    let sip_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO sales_item_promotions (id, pos_invoice_item_id, promotion_id, discount_amount, store_burden, supplier_burden) \
         VALUES (?, ?, ?, ?, 0, ?)",
    )
    .bind(sip_id.to_string())
    .bind(Uuid::now_v7().to_string())
    .bind(promotion_id.to_string())
    .bind(burden)
    .bind(burden)
    .execute(&mut *conn)
    .await
    .expect("seed sales item promotion");
    sqlx::query("SET FOREIGN_KEY_CHECKS = 1")
        .execute(&mut *conn)
        .await
        .expect("nyalakan FK");
}

#[tokio::test]
#[serial]
async fn pembayaran_tagihan_mengkredit_beban_supplier() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    for (code, name, account_type) in [
        ("1-1000", "Kas", "Asset"),
        ("2-1000", "Utang Usaha", "Liability"),
    ] {
        sqlx::query(
            "INSERT INTO chart_of_accounts (id, code, name, type) VALUES (?, ?, ?, ?) \
             ON DUPLICATE KEY UPDATE name = VALUES(name)",
        )
        .bind(uuid::Uuid::now_v7().to_string())
        .bind(code)
        .bind(name)
        .bind(account_type)
        .execute(&pool)
        .await
        .expect("seed akun jurnal");
    }

    let state = AppState::new(pool.clone(), config());
    let app = router(&state).with_state(state.clone()).layer(axum::middleware::from_fn(|mut req: axum::http::Request<axum::body::Body>, next: axum::middleware::Next| async move {
        req.extensions_mut().insert(shared::middleware::AuthUser { user_id: uuid::Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap(), role: "admin".to_string(), store_id: None });
        next.run(req).await
    }));

    // Supplier
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/suppliers",
        Some(json!({ "code": "SUP-BURDEN-1", "name": "PT Beban" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let supplier_id: Uuid = response["data"]["id"].as_str().unwrap().parse().unwrap();

    seed_burden(&pool, supplier_id, "30.00").await;

    // Invoice total 30, beban 30 -> kredit penuh, kas 0.
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-invoices",
        Some(json!({
            "supplier_id": supplier_id,
            "invoice_number": "BURDEN-1",
            "issue_date": "2026-01-05",
            "total_amount": "30.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let invoice_id = response["data"]["id"].as_str().unwrap().to_string();

    let (status, response) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/purchase-invoices/{invoice_id}/pay"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["data"]["status"], "paid");
    assert_eq!(response["data"]["paid_amount"], "30.00");

    let unsettled: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM sales_item_promotions sip JOIN promotions p ON p.id = sip.promotion_id \
         WHERE p.sponsor_supplier_id = ? AND sip.settled_at IS NULL",
    )
    .bind(supplier_id.to_string())
    .fetch_one(&pool)
    .await
    .expect("hitung unsettled");
    assert_eq!(unsettled, 0);

    let settled: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM sales_item_promotions sip JOIN promotions p ON p.id = sip.promotion_id \
         WHERE p.sponsor_supplier_id = ? AND sip.settled_at IS NOT NULL \
           AND sip.settled_purchase_invoice_id = ?",
    )
    .bind(supplier_id.to_string())
    .bind(&invoice_id)
    .fetch_one(&pool)
    .await
    .expect("hitung settled");
    assert_eq!(settled, 1);

    reset_all(&pool).await;
}

#[tokio::test]
#[serial]
async fn pembayaran_tagihan_tidak_menandai_beban_bila_kredit_tidak_diterapkan() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    for (code, name, account_type) in [
        ("1-1000", "Kas", "Asset"),
        ("2-1000", "Utang Usaha", "Liability"),
    ] {
        sqlx::query(
            "INSERT INTO chart_of_accounts (id, code, name, type) VALUES (?, ?, ?, ?) \
             ON DUPLICATE KEY UPDATE name = VALUES(name)",
        )
        .bind(uuid::Uuid::now_v7().to_string())
        .bind(code)
        .bind(name)
        .bind(account_type)
        .execute(&pool)
        .await
        .expect("seed akun jurnal");
    }

    let state = AppState::new(pool.clone(), config());
    let app = router(&state).with_state(state.clone()).layer(axum::middleware::from_fn(|mut req: axum::http::Request<axum::body::Body>, next: axum::middleware::Next| async move {
        req.extensions_mut().insert(shared::middleware::AuthUser { user_id: uuid::Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap(), role: "admin".to_string(), store_id: None });
        next.run(req).await
    }));

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/suppliers",
        Some(json!({ "code": "SUP-BURDEN-2", "name": "PT Beban 2" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let supplier_id: Uuid = response["data"]["id"].as_str().unwrap().parse().unwrap();

    seed_burden(&pool, supplier_id, "30.00").await;

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-invoices",
        Some(json!({
            "supplier_id": supplier_id,
            "invoice_number": "BURDEN-2",
            "issue_date": "2026-01-05",
            "total_amount": "100.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let invoice_id = response["data"]["id"].as_str().unwrap().to_string();

    // Bayar penuh dengan kas: kredit tidak diterapkan.
    let (status, response) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/purchase-invoices/{invoice_id}/pay"),
        Some(json!({ "amount": "100.00" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["data"]["paid_amount"], "100.00");

    let unsettled: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM sales_item_promotions sip JOIN promotions p ON p.id = sip.promotion_id \
         WHERE p.sponsor_supplier_id = ? AND sip.settled_at IS NULL",
    )
    .bind(supplier_id.to_string())
    .fetch_one(&pool)
    .await
    .expect("hitung unsettled");
    assert_eq!(unsettled, 1);

    reset_all(&pool).await;
}

#[tokio::test]
#[serial]
async fn pembayaran_tagihan_parsial_tidak_menandai_beban_tidak_tercakup() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    for (code, name, account_type) in [
        ("1-1000", "Kas", "Asset"),
        ("2-1000", "Utang Usaha", "Liability"),
    ] {
        sqlx::query(
            "INSERT INTO chart_of_accounts (id, code, name, type) VALUES (?, ?, ?, ?) \
             ON DUPLICATE KEY UPDATE name = VALUES(name)",
        )
        .bind(uuid::Uuid::now_v7().to_string())
        .bind(code)
        .bind(name)
        .bind(account_type)
        .execute(&pool)
        .await
        .expect("seed akun jurnal");
    }

    let state = AppState::new(pool.clone(), config());
    let app = router(&state).with_state(state.clone()).layer(axum::middleware::from_fn(|mut req: axum::http::Request<axum::body::Body>, next: axum::middleware::Next| async move {
        req.extensions_mut().insert(shared::middleware::AuthUser { user_id: uuid::Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap(), role: "admin".to_string(), store_id: None });
        next.run(req).await
    }));

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/suppliers",
        Some(json!({ "code": "SUP-BURDEN-3", "name": "PT Beban 3" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let supplier_id: Uuid = response["data"]["id"].as_str().unwrap().parse().unwrap();

    seed_burden(&pool, supplier_id, "30.00").await;

    // Invoice total 20, beban 30: kredit tidak mencukupi satu beban utuh,
    // jadi beban tetap belum diselesaikan.
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-invoices",
        Some(json!({
            "supplier_id": supplier_id,
            "invoice_number": "BURDEN-3",
            "issue_date": "2026-01-05",
            "total_amount": "20.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let invoice_id = response["data"]["id"].as_str().unwrap().to_string();

    let (status, response) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/purchase-invoices/{invoice_id}/pay"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["data"]["paid_amount"], "20.00");

    let unsettled: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM sales_item_promotions sip JOIN promotions p ON p.id = sip.promotion_id \
         WHERE p.sponsor_supplier_id = ? AND sip.settled_at IS NULL",
    )
    .bind(supplier_id.to_string())
    .fetch_one(&pool)
    .await
    .expect("hitung unsettled");
    assert_eq!(unsettled, 1);

    reset_all(&pool).await;
}
