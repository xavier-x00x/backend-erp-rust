//! Test three-way matching: pembayaran hanya boleh bila jumlah tagihan tidak
//! melebihi pesanan dan penerimaan.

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
        "DELETE FROM journal_entry_lines WHERE journal_entry_id IN \
         (SELECT id FROM journal_entries WHERE reference_number LIKE 'TWM-%' \
          OR reference_number LIKE 'GR-TWM-%')",
        "DELETE FROM journal_entries WHERE reference_number LIKE 'TWM-%' \
         OR reference_number LIKE 'GR-TWM-%'",
        "DELETE FROM purchase_invoice_items WHERE purchase_invoice_id IN \
         (SELECT id FROM purchase_invoices WHERE invoice_number LIKE 'TWM-%')",
        "DELETE FROM purchase_invoices WHERE invoice_number LIKE 'TWM-%'",
        "DELETE FROM goods_receipt_items WHERE goods_receipt_id IN \
         (SELECT id FROM goods_receipts WHERE reference_number LIKE 'GR-TWM-%')",
        "DELETE FROM goods_receipts WHERE reference_number LIKE 'GR-TWM-%'",
        "DELETE FROM purchase_order_items WHERE purchase_order_id IN \
         (SELECT id FROM purchase_orders WHERE reference_number LIKE 'PO-TWM-%')",
        "DELETE FROM purchase_orders WHERE reference_number LIKE 'PO-TWM-%'",
        "DELETE FROM suppliers WHERE code LIKE 'SUP-TWM%'",
    ] {
        sqlx::query(statement)
            .execute(&mut *conn)
            .await
            .expect("reset tabel three-way match");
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

#[tokio::test]
#[serial]
async fn three_way_match_http() {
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
        .expect("seed akun jurnal harus sukses");
    }

    let product_id: String = sqlx::query_scalar("SELECT id FROM products LIMIT 1")
        .fetch_one(&pool)
        .await
        .expect("produk harus ada");
    let warehouse_id: String = sqlx::query_scalar("SELECT id FROM warehouses LIMIT 1")
        .fetch_one(&pool)
        .await
        .expect("gudang harus ada");

    let state = AppState::new(pool.clone(), config());
    let app = router(&state).with_state(state.clone()).layer(axum::middleware::from_fn(|mut req: axum::http::Request<axum::body::Body>, next: axum::middleware::Next| async move {
        req.extensions_mut().insert(shared::middleware::AuthUser { user_id: uuid::Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap(), role: "admin".to_string(), store_id: None });
        next.run(req).await
    }));

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/suppliers",
        Some(json!({ "code": "SUP-TWM-1", "name": "PT Tiga Arah" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let supplier_id = response["data"]["id"].as_str().expect("id ada").to_string();

    // pesanan pembelian
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-orders",
        Some(json!({
            "supplier_id": supplier_id,
            "reference_number": "PO-TWM-1",
            "total_amount": "20.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let po_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-order-items",
        Some(json!({
            "purchase_order_id": po_id,
            "product_id": product_id,
            "quantity": 2,
            "unit_price": "10.00",
            "total_price": "20.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, _) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/purchase-orders/{po_id}/approve"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // penerimaan barang
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipts",
        Some(json!({
            "purchase_order_id": po_id,
            "reference_number": "GR-TWM-1",
            "warehouse_id": warehouse_id
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let gr_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipt-items",
        Some(json!({
            "goods_receipt_id": gr_id,
            "product_id": product_id,
            "quantity": 2,
            "unit_price": "10.00",
            "total_price": "20.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, _) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/goods-receipts/{gr_id}/post"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // tagihan yang cocok
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-invoices",
        Some(json!({
            "supplier_id": supplier_id,
            "purchase_order_id": po_id,
            "invoice_number": "TWM-1",
            "issue_date": "2026-01-05",
            "due_date": "2026-02-05",
            "total_amount": "20.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let invoice_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-invoice-items",
        Some(json!({
            "purchase_invoice_id": invoice_id,
            "product_id": product_id,
            "quantity": 2,
            "unit_price": "10.00",
            "total_price": "20.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, _) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/purchase-invoices/{invoice_id}/pay"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // tagihan yang tidak cocok (jumlah melebihi penerimaan)
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-invoices",
        Some(json!({
            "supplier_id": supplier_id,
            "purchase_order_id": po_id,
            "invoice_number": "TWM-2",
            "issue_date": "2026-01-05",
            "due_date": "2026-02-05",
            "total_amount": "10.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let bad_invoice_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-invoice-items",
        Some(json!({
            "purchase_invoice_id": bad_invoice_id,
            "product_id": product_id,
            "quantity": 1,
            "unit_price": "10.00",
            "total_price": "10.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, response) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/purchase-invoices/{bad_invoice_id}/pay"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    reset_all(&pool).await;
}
