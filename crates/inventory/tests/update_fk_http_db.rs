//! Test HTTP update inventory dengan id relasi yang tidak ada: harus 422, bukan 500.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use inventory::presentation::routes::router;
use inventory::{
    domain::{store::Store, warehouse::Warehouse},
    infrastructure::repositories::{
        store_repository::SqlxStoreRepository, warehouse_repository::SqlxWarehouseRepository,
    },
    ports::{store_repository::StoreRepository, warehouse_repository::WarehouseRepository},
};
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
        "DELETE FROM monthly_ap_balances",
        "DELETE FROM production_batches",
        "DELETE FROM stock_opnames",
        "DELETE FROM warehouses",
        "DELETE FROM stores",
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

async fn put(app: &Router, uri: &str, body: Value) -> (StatusCode, Value) {
    let req = Request::builder()
        .method("PUT")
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

#[tokio::test]
#[serial]
async fn put_warehouse_dengan_store_tidak_ada_mengembalikan_422() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let store = Store::new("S1", "Toko 1", None).expect("data valid");
    SqlxStoreRepository::new(pool.clone())
        .create(&store)
        .await
        .expect("seed toko harus sukses");
    let warehouse = Warehouse::new(Some(store.id), "W1", "Gudang 1").expect("data valid");
    SqlxWarehouseRepository::new(pool.clone())
        .create(&warehouse)
        .await
        .expect("seed gudang harus sukses");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let (status, response) = put(
        &app,
        &format!("/api/v1/inventory/warehouses/{}", warehouse.id),
        json!({
            "store_id": uuid::Uuid::now_v7().to_string(),
            "code": "W1",
            "name": "Gudang 1",
            "is_active": true
        }),
    )
    .await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");
}
