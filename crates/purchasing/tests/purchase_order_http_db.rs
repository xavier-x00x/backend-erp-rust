//! Test HTTP purchase order dan itemnya: create, list, get, duplikat (409), relasi tidak ada (422).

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
        "DELETE FROM purchase_order_items",
        "DELETE FROM purchase_orders",
        "DELETE FROM product_suppliers",
        "DELETE FROM suppliers",
        "DELETE FROM products WHERE sku LIKE 'SKU-PO%'",
    ] {
        sqlx::query(statement)
            .execute(&mut *conn)
            .await
            .expect("reset tabel purchasing");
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
async fn purchase_order_dan_item_http() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router(&state).with_state(state.clone()).layer(axum::middleware::from_fn(|mut req: axum::http::Request<axum::body::Body>, next: axum::middleware::Next| async move {
        req.extensions_mut().insert(shared::middleware::AuthUser { user_id: uuid::Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap(), role: "admin".to_string(), store_id: None });
        next.run(req).await
    }));

    // seed supplier lewat HTTP dan produk lewat SQL
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/suppliers",
        Some(json!({ "code": "SUP-PO-1", "name": "PT Sumber" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let supplier_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let product_id = uuid::Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO products (id, sku, name) VALUES (?, ?, ?)")
        .bind(&product_id)
        .bind("SKU-PO-1")
        .bind("Produk Uji")
        .execute(&pool)
        .await
        .expect("seed produk harus sukses");

    // create PO: status selalu draft
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-orders",
        Some(json!({
            "supplier_id": supplier_id,
            "reference_number": "  PO-1  ",
            "total_amount": "100.00",
            "tax_amount": "11.00",
            "notes": "pesanan uji",
            "expected_delivery": "2026-02-01"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(response["data"]["reference_number"], "PO-1");
    assert_eq!(response["data"]["status"], "draft");
    assert_eq!(response["data"]["expected_delivery"], "2026-02-01");
    let order_id = response["data"]["id"].as_str().expect("id ada").to_string();

    // nomor referensi duplikat harus 409, bukan 500
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-orders",
        Some(json!({
            "supplier_id": supplier_id,
            "reference_number": "PO-1",
            "total_amount": "1.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(response["errors"][0]["code"], "ERR_CONFLICT");

    // supplier tidak ada harus 422, bukan 500
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-orders",
        Some(json!({
            "supplier_id": uuid::Uuid::now_v7(),
            "reference_number": "PO-2",
            "total_amount": "1.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    // list dan get PO
    let (status, response) = send(&app, "GET", "/api/v1/purchasing/purchase-orders", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"].as_array().expect("array").len(), 1);

    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/purchasing/purchase-orders/{order_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["id"], order_id);

    // create item
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-order-items",
        Some(json!({
            "purchase_order_id": order_id,
            "product_id": product_id,
            "quantity": 2,
            "unit_price": "10.00",
            "discount_percent": "5",
            "tax_rate": "11",
            "total_price": "20.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(response["data"]["quantity"], "2.000");
    let item_id = response["data"]["id"].as_str().expect("id ada").to_string();

    // PO tidak ada harus 422, bukan 500
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-order-items",
        Some(json!({
            "purchase_order_id": uuid::Uuid::now_v7(),
            "product_id": product_id,
            "quantity": 1,
            "unit_price": "1.00",
            "total_price": "1.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    // list item dengan filter PO
    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/purchasing/purchase-order-items?purchase_order_id={order_id}"),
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
        &format!("/api/v1/purchasing/purchase-order-items/{item_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["purchase_order_id"], order_id);

    let (status, _) = send(
        &app,
        "GET",
        &format!(
            "/api/v1/purchasing/purchase-order-items/{}",
            uuid::Uuid::now_v7()
        ),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
