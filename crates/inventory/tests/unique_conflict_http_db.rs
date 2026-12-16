//! Test HTTP create dan update inventory dengan kode duplikat: harus 409, bukan 500.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use inventory::presentation::routes::router;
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
        "DELETE FROM production_batches",
        "DELETE FROM monthly_ap_balances",
        "DELETE FROM warehouses",
        "DELETE FROM stores",
        "DELETE FROM work_centers",
        "DELETE FROM products WHERE sku LIKE 'SKU-UNIQ%'",
    ] {
        sqlx::query(statement)
            .execute(&mut *conn)
            .await
            .expect("reset tabel inventory");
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

async fn send(app: &Router, method: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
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

fn id_of(body: &Value) -> String {
    body["data"]["id"].as_str().expect("id ada").to_string()
}

fn assert_conflict(status: StatusCode, body: &Value, uri: &str) {
    assert_eq!(status, StatusCode::CONFLICT, "uri: {uri}");
    assert_eq!(body["errors"][0]["code"], "ERR_CONFLICT", "uri: {uri}");
}

#[tokio::test]
#[serial]
async fn kode_duplikat_mengembalikan_409() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    // Toko: create dan update dengan kode yang sudah ada.
    let (status, body) = send(
        &app,
        "POST",
        "/api/v1/inventory/stores",
        json!({ "code": "S1", "name": "Toko 1" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let store_id = id_of(&body);

    let (status, body) = send(
        &app,
        "POST",
        "/api/v1/inventory/stores",
        json!({ "code": "S1", "name": "Toko 2" }),
    )
    .await;
    assert_conflict(status, &body, "POST /stores");

    let (status, body) = send(
        &app,
        "POST",
        "/api/v1/inventory/stores",
        json!({ "code": "S2", "name": "Toko 2" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let store2_id = id_of(&body);

    let (status, body) = send(
        &app,
        "PUT",
        &format!("/api/v1/inventory/stores/{store2_id}"),
        json!({ "code": "S1", "name": "Toko 2", "address": null, "is_active": true }),
    )
    .await;
    assert_conflict(status, &body, "PUT /stores/{id}");

    // Gudang: create dan update dengan kode yang sudah ada.
    let (status, body) = send(
        &app,
        "POST",
        "/api/v1/inventory/warehouses",
        json!({ "store_id": store_id, "code": "W1", "name": "Gudang 1" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let warehouse_id = id_of(&body);

    let (status, body) = send(
        &app,
        "POST",
        "/api/v1/inventory/warehouses",
        json!({ "store_id": store_id, "code": "W1", "name": "Gudang 2" }),
    )
    .await;
    assert_conflict(status, &body, "POST /warehouses");

    let (status, body) = send(
        &app,
        "POST",
        "/api/v1/inventory/warehouses",
        json!({ "store_id": store_id, "code": "W2", "name": "Gudang 2" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let warehouse2_id = id_of(&body);

    let (status, body) = send(
        &app,
        "PUT",
        &format!("/api/v1/inventory/warehouses/{warehouse2_id}"),
        json!({ "store_id": store_id, "code": "W1", "name": "Gudang 2", "is_active": true }),
    )
    .await;
    assert_conflict(status, &body, "PUT /warehouses/{id}");

    // Work center: create dan update dengan kode yang sudah ada.
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/inventory/work-centers",
        json!({ "code": "WC1", "name": "Work Center 1" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, body) = send(
        &app,
        "POST",
        "/api/v1/inventory/work-centers",
        json!({ "code": "WC1", "name": "Work Center 2" }),
    )
    .await;
    assert_conflict(status, &body, "POST /work-centers");

    let (status, body) = send(
        &app,
        "POST",
        "/api/v1/inventory/work-centers",
        json!({ "code": "WC2", "name": "Work Center 2" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let work_center2_id = id_of(&body);

    let (status, body) = send(
        &app,
        "PUT",
        &format!("/api/v1/inventory/work-centers/{work_center2_id}"),
        json!({ "code": "WC1", "name": "Work Center 2", "description": null, "is_active": true }),
    )
    .await;
    assert_conflict(status, &body, "PUT /work-centers/{id}");

    // Batch produksi: nomor batch duplikat.
    let product_id = uuid::Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO products (id, sku, name) VALUES (?, ?, ?)")
        .bind(&product_id)
        .bind("SKU-UNIQ-1")
        .bind("Produk Uji")
        .execute(&pool)
        .await
        .expect("seed produk harus sukses");

    let batch = json!({
        "product_id": product_id,
        "batch_number": "BATCH-UNIQ-1",
        "quantity_planned": 10
    });
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/inventory/production-batches",
        batch.clone(),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, body) = send(&app, "POST", "/api/v1/inventory/production-batches", batch).await;
    assert_conflict(status, &body, "POST /production-batches");

    // Saldo AP bulanan: gudang dan bulan yang sama.
    let balance = json!({
        "warehouse_id": warehouse_id,
        "month": "2026-03-01",
        "total_amount": "10.00",
        "paid_amount": "0.00"
    });
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/inventory/monthly-ap-balances",
        balance.clone(),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, body) = send(
        &app,
        "POST",
        "/api/v1/inventory/monthly-ap-balances",
        balance,
    )
    .await;
    assert_conflict(status, &body, "POST /monthly-ap-balances");
}
