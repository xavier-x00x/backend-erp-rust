use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use inventory::presentation::routes::router;
use serial_test::serial;
use shared::{config::Config, state::AppState};
use sqlx::MySqlPool;
use tower::ServiceExt;
use uuid::Uuid;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL).await.expect("db")
}

async fn reset_all(pool: &MySqlPool) {
    let mut conn = pool.acquire().await.expect("conn");
    sqlx::query("SET FOREIGN_KEY_CHECKS = 0")
        .execute(&mut *conn)
        .await
        .unwrap();
    for q in [
        "DELETE FROM stock_transfer_plannings",
        "DELETE FROM stock_transfer_items",
        "DELETE FROM stock_transfers",
        "DELETE FROM pos_invoice_items",
        "DELETE FROM pos_invoices",
        "DELETE FROM inventory_stocks",
        "DELETE FROM products",
        "DELETE FROM warehouses",
        "DELETE FROM stores",
        "DELETE FROM uoms",
    ] {
        sqlx::query(q).execute(&mut *conn).await.unwrap();
    }
    sqlx::query("SET FOREIGN_KEY_CHECKS = 1")
        .execute(&mut *conn)
        .await
        .unwrap();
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

async fn seed_basic(pool: &MySqlPool) -> (String, String) {
    let store_id = Uuid::now_v7().to_string();
    let wh_id = Uuid::now_v7().to_string();
    let product_id = Uuid::now_v7().to_string();
    let uom_id = Uuid::now_v7().to_string();
    let mut conn = pool.acquire().await.unwrap();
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
    .bind(&wh_id)
    .bind(&store_id)
    .bind("W1")
    .bind("W1")
    .bind(true)
    .execute(&mut *conn)
    .await
    .unwrap();
    sqlx::query("INSERT INTO uoms (id, code, name) VALUES (?, ?, ?)")
        .bind(&uom_id)
        .bind("PCS")
        .bind("Pieces")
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
    let stock_id = Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO inventory_stocks (id, warehouse_id, product_id, quantity, average_buy_price) VALUES (?, ?, ?, ?, ?)")
        .bind(&stock_id).bind(&wh_id).bind(&product_id).bind(10).bind("5.00").execute(&mut *conn).await.unwrap();
    drop(conn);
    (wh_id, product_id)
}

#[tokio::test]
#[serial]
async fn report_stock_valuation_ok() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let (wh_id, _) = seed_basic(&pool).await;
    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);
    let req = Request::builder()
        .method("GET")
        .uri(format!(
            "/api/v1/inventory/reports/stock-valuation?warehouse_id={}",
            wh_id
        ))
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
#[serial]
async fn report_stock_movement_ok() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let (wh_id, product_id) = seed_basic(&pool).await;
    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);
    let req = Request::builder()
        .method("GET")
        .uri(format!(
            "/api/v1/inventory/reports/stock-movement?warehouse_id={}&product_id={}",
            wh_id, product_id
        ))
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
#[serial]
async fn report_low_stock_ok() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let (wh_id, _) = seed_basic(&pool).await;
    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);
    let req = Request::builder()
        .method("GET")
        .uri(format!(
            "/api/v1/inventory/reports/low-stock?warehouse_id={}&threshold=100",
            wh_id
        ))
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
#[serial]
async fn report_unfulfilled_transfers_ok() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);
    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/inventory/reports/unfulfilled-transfers")
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
#[serial]
async fn report_dead_stock_ok() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let (wh_id, _) = seed_basic(&pool).await;
    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);
    let req = Request::builder().method("GET")
        .uri(format!("/api/v1/inventory/reports/dead-stock?warehouse_id={}&inactive_days=30&classification=ALL", wh_id))
        .body(Body::empty()).unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}
