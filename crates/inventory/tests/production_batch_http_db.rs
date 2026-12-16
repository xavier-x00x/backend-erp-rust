use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use bigdecimal::BigDecimal;
use inventory::presentation::routes::router;
use serde_json::json;
use serial_test::serial;
use shared::{config::Config, state::AppState};
use sqlx::MySqlPool;
use tower::ServiceExt;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";

// Kolom kuantitas batch `DECIMAL(10,2)`, jadi nilai pecahan harus utuh.
#[tokio::test]
#[serial]
async fn production_batch_keeps_fractional_planned_quantity() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let product_id = uuid::Uuid::now_v7().to_string();
    let mut conn = pool.acquire().await.expect("conn");
    sqlx::query("INSERT INTO products (id, sku, name, price) VALUES (?, ?, ?, ?)")
        .bind(&product_id)
        .bind("P1")
        .bind("Product 1")
        .bind(10.0)
        .execute(&mut *conn)
        .await
        .unwrap();
    drop(conn);

    let app = router().with_state(AppState::new(pool.clone(), config()));
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/inventory/production-batches")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "product_id": product_id,
                "batch_number": "BATCH-PECAHAN",
                "quantity_planned": 2.75,
                "quantity_produced": 0
            })
            .to_string(),
        ))
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["data"]["quantity_planned"], "2.75");

    let planned: BigDecimal = sqlx::query_scalar(
        "SELECT quantity_planned FROM production_batches WHERE batch_number = ?",
    )
    .bind("BATCH-PECAHAN")
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(planned, "2.75".parse::<BigDecimal>().unwrap());
}

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL).await.expect("db")
}
async fn reset_all(pool: &MySqlPool) {
    let mut conn = pool.acquire().await.expect("conn");
    // Matikan cek FK agar reset tidak bergantung pada tabel modul lain.
    sqlx::query("SET FOREIGN_KEY_CHECKS = 0")
        .execute(&mut *conn)
        .await
        .expect("matikan FK");
    sqlx::query("DELETE FROM monthly_ap_balances")
        .execute(&mut *conn)
        .await
        .expect("reset mab");
    sqlx::query("DELETE FROM production_batches")
        .execute(&mut *conn)
        .await
        .expect("reset pb");
    sqlx::query("DELETE FROM stock_opnames")
        .execute(&mut *conn)
        .await
        .expect("reset so");
    sqlx::query("DELETE FROM stock_disposals")
        .execute(&mut *conn)
        .await
        .expect("reset sd");
    sqlx::query("DELETE FROM stock_adjustments")
        .execute(&mut *conn)
        .await
        .expect("reset sa");
    sqlx::query("DELETE FROM warehouses")
        .execute(&mut *conn)
        .await
        .expect("reset wh");
    sqlx::query("DELETE FROM stores")
        .execute(&mut *conn)
        .await
        .expect("reset store");
    sqlx::query("DELETE FROM products")
        .execute(&mut *conn)
        .await
        .expect("reset product");
    sqlx::query("DELETE FROM work_centers")
        .execute(&mut *conn)
        .await
        .expect("reset wc");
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

#[tokio::test]
#[serial]
async fn production_batch_crud() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let product_id = uuid::Uuid::now_v7().to_string();
    let mut conn = pool.acquire().await.expect("conn");
    sqlx::query("INSERT INTO products (id, sku, name, price) VALUES (?, ?, ?, ?)")
        .bind(&product_id)
        .bind("P1")
        .bind("Product 1")
        .bind(10.0)
        .execute(&mut *conn)
        .await
        .unwrap();
    drop(conn);

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/inventory/production-batches")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "product_id": product_id,
                "batch_number": "BATCH-1",
                "quantity_planned": 100,
                "quantity_produced": 0
            })
            .to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(json["data"]["id"].as_str().is_some());
    assert_eq!(json["data"]["status"], "planned");
    let req = Request::builder()
        .method("GET")
        .uri(format!(
            "/api/v1/inventory/production-batches/{}",
            json["data"]["id"].as_str().unwrap()
        ))
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // produk tidak ada harus 422, bukan 500
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/inventory/production-batches")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "product_id": uuid::Uuid::now_v7().to_string(),
                "batch_number": "BATCH-UNKNOWN",
                "quantity_planned": 1
            })
            .to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
}
