//! Test persetujuan PO dan batas jumlah penerimaan terhadap pesanan.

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
        "DELETE FROM goods_receipt_items WHERE goods_receipt_id IN \
         (SELECT id FROM goods_receipts WHERE reference_number LIKE 'GR-POAP-%')",
        "DELETE FROM goods_receipts WHERE reference_number LIKE 'GR-POAP-%'",
        "DELETE FROM purchase_order_items WHERE purchase_order_id IN \
         (SELECT id FROM purchase_orders WHERE reference_number LIKE 'PO-POAP-%')",
        "DELETE FROM purchase_orders WHERE reference_number LIKE 'PO-POAP-%'",
        "DELETE FROM suppliers WHERE code LIKE 'SUP-POAP%'",
    ] {
        sqlx::query(statement)
            .execute(&mut *conn)
            .await
            .expect("reset tabel persetujuan PO");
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
async fn persetujuan_po_http() {
    let pool = test_pool().await;
    reset_all(&pool).await;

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
        Some(json!({ "code": "SUP-POAP-1", "name": "PT Setuju" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let supplier_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-orders",
        Some(json!({
            "supplier_id": supplier_id,
            "reference_number": "PO-POAP-1",
            "total_amount": "20.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let po_id = response["data"]["id"].as_str().expect("id ada").to_string();
    assert_eq!(response["data"]["status"], "draft");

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

    // penerimaan sebelum persetujuan harus 422
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipts",
        Some(json!({
            "purchase_order_id": po_id,
            "reference_number": "GR-POAP-0",
            "warehouse_id": warehouse_id
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // setujui PO draft
    let (status, response) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/purchase-orders/{po_id}/approve"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["status"], "approved");

    // setujui lagi harus 409
    let (status, _) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/purchase-orders/{po_id}/approve"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // penerimaan dalam batas pesanan
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipts",
        Some(json!({
            "purchase_order_id": po_id,
            "reference_number": "GR-POAP-1",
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

    // penerimaan melebihi pesanan harus 422
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipts",
        Some(json!({
            "purchase_order_id": po_id,
            "reference_number": "GR-POAP-2",
            "warehouse_id": warehouse_id
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let gr2_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipt-items",
        Some(json!({
            "goods_receipt_id": gr2_id,
            "product_id": product_id,
            "quantity": 1,
            "unit_price": "10.00",
            "total_price": "10.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    reset_all(&pool).await;
}
