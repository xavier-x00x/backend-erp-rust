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
    for q in [
        "DELETE FROM stock_disposals",
        "DELETE FROM stock_adjustments",
        "DELETE FROM inventory_stocks",
        "DELETE FROM stock_opnames",
        "DELETE FROM production_batches",
        "DELETE FROM monthly_ap_balances",
        "DELETE FROM warehouses",
        "DELETE FROM stores",
        "DELETE FROM products",
    ] {
        sqlx::query(q).execute(&mut *conn).await.expect("reset");
    }
    sqlx::query("SET FOREIGN_KEY_CHECKS = 1")
        .execute(&mut *conn)
        .await
        .expect("aktifkan FK");
    drop(conn);
}
fn config() -> Config {
    Config {
        app_port: 0,
        database_url: TEST_DATABASE_URL.to_string(),
        jwt_secret: "rahasia-uji-minimal-32-karakter-ya".to_string(),
        jwt_expiry_seconds: 3600,
    }
}

#[tokio::test]
#[serial]
async fn concurrent_reduction_keeps_stock_non_negative() {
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
    sqlx::query(
        "INSERT INTO products (id, sku, name, price, stock_quantity) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&product_id)
    .bind("P1")
    .bind("Product 1")
    .bind(10.0)
    .bind(10)
    .execute(&mut *conn)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO inventory_stocks (id, warehouse_id, product_id, quantity) VALUES (?, ?, ?, ?)",
    )
    .bind(uuid::Uuid::now_v7().to_string())
    .bind(&warehouse_id)
    .bind(&product_id)
    .bind(10)
    .execute(&mut *conn)
    .await
    .unwrap();
    drop(conn);

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let make_req = |qty: i32| {
        Request::builder()
            .method("POST")
            .uri("/api/v1/inventory/stock-disposals")
            .header("content-type", "application/json")
            .body(Body::from(
                json!({
                    "warehouse_id": warehouse_id,
                    "product_id": product_id,
                    "quantity": qty,
                    "reason": "DAMAGED"
                })
                .to_string(),
            ))
            .unwrap()
    };

    let (r1, r2) = tokio::join!(
        app.clone().oneshot(make_req(6)),
        app.clone().oneshot(make_req(6))
    );
    let s1 = r1.unwrap().status();
    let s2 = r2.unwrap().status();
    // Exactly one succeeds, the other is rejected.
    let successes = [s1, s2]
        .iter()
        .filter(|s| **s == StatusCode::CREATED)
        .count();
    assert_eq!(successes, 1);

    let mut conn = pool.acquire().await.unwrap();
    let stock: bigdecimal::BigDecimal = sqlx::query_scalar(
        "SELECT quantity FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
    )
    .bind(&warehouse_id)
    .bind(&product_id)
    .fetch_one(&mut *conn)
    .await
    .unwrap();
    drop(conn);
    assert_eq!(stock, bigdecimal::BigDecimal::from(4));
}
