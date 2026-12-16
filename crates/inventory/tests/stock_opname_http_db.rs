use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use inventory::presentation::routes::router;
use serde_json::json;
use serial_test::serial;
use shared::{config::Config, state::AppState};
use sqlx::MySqlPool;
use tower::ServiceExt;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";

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
async fn stock_opname_crud() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let store_id = uuid::Uuid::now_v7().to_string();
    let warehouse_id = uuid::Uuid::now_v7().to_string();
    let product_id = uuid::Uuid::now_v7().to_string();
    let mut conn = pool.acquire().await.expect("conn");
    sqlx::query("INSERT INTO stores (id, code, name, is_active) VALUES (?, ?, ?, ?)")
        .bind(&store_id)
        .bind("S1")
        .bind("Store 1")
        .bind(true)
        .execute(&mut *conn)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO warehouses (id, store_id, code, name, is_active) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&warehouse_id)
    .bind(&store_id)
    .bind("W1")
    .bind("Warehouse 1")
    .bind(true)
    .execute(&mut *conn)
    .await
    .unwrap();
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
        .uri("/api/v1/inventory/stock-opnames")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "warehouse_id": warehouse_id,
                "product_id": product_id,
                "physical_count": 10,
                "system_count": 8,
                "checked_by": null,
                "notes": "note"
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
    assert_eq!(json["data"]["variance"], "2");
    assert_eq!(json["data"]["status"], "pending");
    let req = Request::builder()
        .method("GET")
        .uri(format!(
            "/api/v1/inventory/stock-opnames/{}",
            json["data"]["id"].as_str().unwrap()
        ))
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // setujui opname: selisih masuk ke stok dalam satu transaksi
    let opname_id = json["data"]["id"].as_str().unwrap().to_string();
    let req = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/inventory/stock-opnames/{opname_id}/approve"
        ))
        .header("content-type", "application/json")
        .body(Body::from(json!({ "checked_by": null }).to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["data"]["status"], "approved");
    let stock: bigdecimal::BigDecimal = sqlx::query_scalar(
        "SELECT quantity FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
    )
    .bind(&warehouse_id)
    .bind(&product_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(stock, bigdecimal::BigDecimal::from(2));

    // setujui dua kali harus 409
    let req = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/inventory/stock-opnames/{opname_id}/approve"
        ))
        .header("content-type", "application/json")
        .body(Body::from(json!({ "checked_by": null }).to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CONFLICT);

    // gudang tidak ada harus 422, bukan 500
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/inventory/stock-opnames")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "warehouse_id": uuid::Uuid::now_v7().to_string(),
                "product_id": product_id,
                "physical_count": 1,
                "system_count": 0
            })
            .to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
}
