//! Test HTTP penerimaan barang dan itemnya: create, list, get, duplikat (409), relasi tidak ada (422).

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
         (SELECT id FROM goods_receipts WHERE reference_number LIKE 'GR-%')",
        "DELETE FROM goods_receipts WHERE reference_number LIKE 'GR-%'",
        "DELETE FROM purchase_order_items WHERE purchase_order_id IN \
         (SELECT id FROM purchase_orders WHERE reference_number LIKE 'PO-GR%')",
        "DELETE FROM purchase_orders WHERE reference_number LIKE 'PO-GR%'",
        "DELETE FROM suppliers WHERE code LIKE 'SUP-GR%'",
        "DELETE FROM warehouses WHERE code LIKE 'WH-GR%'",
        "DELETE FROM products WHERE sku LIKE 'SKU-GR%'",
    ] {
        sqlx::query(statement)
            .execute(&mut *conn)
            .await
            .expect("reset tabel penerimaan barang");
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
async fn goods_receipt_dan_item_http() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router(&state).with_state(state.clone()).layer(axum::middleware::from_fn(|mut req: axum::http::Request<axum::body::Body>, next: axum::middleware::Next| async move {
        req.extensions_mut().insert(shared::middleware::AuthUser { user_id: uuid::Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap(), role: "admin".to_string(), store_id: None });
        next.run(req).await
    }));

    // seed supplier lewat HTTP, produk dan gudang lewat SQL.
    // Tabel users milik modul identity, jadi test ini tidak menyisipkan pengguna.
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/suppliers",
        Some(json!({ "code": "SUP-GR-1", "name": "PT Sumber" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let supplier_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let product_id = uuid::Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO products (id, sku, name) VALUES (?, ?, ?)")
        .bind(&product_id)
        .bind("SKU-GR-1")
        .bind("Produk Uji")
        .execute(&pool)
        .await
        .expect("seed produk harus sukses");

    let warehouse_id = uuid::Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO warehouses (id, name, code) VALUES (?, ?, ?)")
        .bind(&warehouse_id)
        .bind("Gudang Uji")
        .bind("WH-GR-1")
        .execute(&pool)
        .await
        .expect("seed gudang harus sukses");

    // PO sebagai induk penerimaan
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-orders",
        Some(json!({
            "supplier_id": supplier_id,
            "reference_number": "PO-GR-1",
            "total_amount": "100.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let order_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, _) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/purchase-orders/{order_id}/approve"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // create penerimaan: status selalu pending
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipts",
        Some(json!({
            "purchase_order_id": order_id,
            "reference_number": "  GR-1  ",
            "warehouse_id": warehouse_id,
            "notes": "terima uji"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(response["data"]["reference_number"], "GR-1");
    assert_eq!(response["data"]["status"], "pending");
    assert_eq!(response["data"]["received_by"], Value::Null);
    let receipt_id = response["data"]["id"].as_str().expect("id ada").to_string();

    // nomor referensi duplikat harus 409, bukan 500
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipts",
        Some(json!({
            "purchase_order_id": order_id,
            "reference_number": "GR-1",
            "warehouse_id": warehouse_id
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(response["errors"][0]["code"], "ERR_CONFLICT");

    // gudang tidak ada harus 422, bukan 500
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipts",
        Some(json!({
            "purchase_order_id": order_id,
            "reference_number": "GR-2",
            "warehouse_id": uuid::Uuid::now_v7()
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    // pengguna penerima tidak ada harus 422, bukan 500
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipts",
        Some(json!({
            "purchase_order_id": order_id,
            "reference_number": "GR-3",
            "warehouse_id": warehouse_id,
            "received_by": uuid::Uuid::now_v7()
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    // list dengan filter PO dan get
    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/purchasing/goods-receipts?purchase_order_id={order_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"].as_array().expect("array").len(), 1);

    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/purchasing/goods-receipts/{receipt_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["purchase_order_id"], order_id);

    // create item penerimaan
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipt-items",
        Some(json!({
            "goods_receipt_id": receipt_id,
            "product_id": product_id,
            "quantity": 3,
            "unit_price": "10.50",
            "total_price": "31.50"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(response["data"]["quantity"], "3.000");
    let item_id = response["data"]["id"].as_str().expect("id ada").to_string();

    // penerimaan tidak ada harus 422, bukan 500
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipt-items",
        Some(json!({
            "goods_receipt_id": uuid::Uuid::now_v7(),
            "product_id": product_id,
            "quantity": 1,
            "unit_price": "1.00",
            "total_price": "1.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    // jumlah di bawah 1 harus 422
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipt-items",
        Some(json!({
            "goods_receipt_id": receipt_id,
            "product_id": product_id,
            "quantity": 0,
            "unit_price": "1.00",
            "total_price": "0.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    // list item dengan filter penerimaan
    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/purchasing/goods-receipt-items?goods_receipt_id={receipt_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"].as_array().expect("array").len(), 1);
    assert_eq!(response["data"][0]["id"], item_id);

    // get item dan id yang tidak ada
    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/purchasing/goods-receipt-items/{item_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["goods_receipt_id"], receipt_id);

    let (status, _) = send(
        &app,
        "GET",
        &format!(
            "/api/v1/purchasing/goods-receipt-items/{}",
            uuid::Uuid::now_v7()
        ),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Bersihkan data uji agar test modul lain tidak tertahan foreign key.
    reset_all(&pool).await;
}
