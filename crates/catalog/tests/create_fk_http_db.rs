//! Test HTTP create catalog dengan id relasi yang tidak ada: harus 422, bukan 500.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use catalog::presentation::routes::router;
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
        "DELETE FROM product_compositions",
        "DELETE FROM product_prices",
        "DELETE FROM price_list_items",
        "DELETE FROM product_uom_conversions",
        "DELETE FROM products",
        "DELETE FROM price_lists",
        "DELETE FROM categories",
        "DELETE FROM brands",
        "DELETE FROM uoms",
    ] {
        sqlx::query(statement)
            .execute(&mut *conn)
            .await
            .expect("reset tabel catalog");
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

async fn post(app: &Router, uri: &str, body: Value) -> (StatusCode, Value) {
    let req = Request::builder()
        .method("POST")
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
async fn create_dengan_id_relasi_tidak_ada_mengembalikan_422() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let unknown = uuid::Uuid::now_v7().to_string();
    let cases = [
        (
            "/api/v1/catalog/categories",
            json!({ "name": "Laptop", "parent_id": unknown }),
        ),
        (
            "/api/v1/catalog/products",
            json!({ "sku": "SKU-FK-1", "name": "Produk", "price": "10.00", "category_id": unknown }),
        ),
        (
            "/api/v1/catalog/price-list-items",
            json!({ "price_list_id": unknown, "product_id": unknown, "price": "10.00" }),
        ),
        (
            "/api/v1/catalog/product-prices",
            json!({ "price_list_id": unknown, "product_id": unknown, "uom_id": unknown, "sell_price": "10.00" }),
        ),
        (
            "/api/v1/catalog/product-compositions",
            json!({
                "product_id": unknown,
                "component_product_id": uuid::Uuid::now_v7().to_string(),
                "quantity": 1,
                "uom_id": unknown
            }),
        ),
        (
            "/api/v1/catalog/product-uom-conversions",
            json!({ "product_id": unknown, "uom_id": unknown, "conversion_rate": "2.00" }),
        ),
    ];

    for (uri, body) in cases {
        let (status, response) = post(&app, uri, body).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "uri: {uri}");
        assert_eq!(
            response["errors"][0]["code"], "ERR_VALIDATION",
            "uri: {uri}"
        );
    }
}
