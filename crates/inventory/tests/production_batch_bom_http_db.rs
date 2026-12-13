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
        "DELETE FROM product_compositions",
        "DELETE FROM production_batches",
        "DELETE FROM stock_disposals",
        "DELETE FROM stock_adjustments",
        "DELETE FROM stock_opnames",
        "DELETE FROM monthly_ap_balances",
        "DELETE FROM warehouses",
        "DELETE FROM stores",
        "DELETE FROM products",
        "DELETE FROM uoms",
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
async fn production_batch_consumes_bom() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let parent_id = uuid::Uuid::now_v7().to_string();
    let component_id = uuid::Uuid::now_v7().to_string();
    let uom_id = uuid::Uuid::now_v7().to_string();
    let mut conn = pool.acquire().await.expect("conn");
    sqlx::query("INSERT INTO uoms (id, code, name) VALUES (?, ?, ?)")
        .bind(&uom_id)
        .bind("PCS-BOM")
        .bind("Pieces")
        .execute(&mut *conn)
        .await
        .unwrap();
    for (id, sku) in [(&parent_id, "PARENT"), (&component_id, "COMP")] {
        sqlx::query(
            "INSERT INTO products (id, sku, name, price, stock_quantity) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(sku)
        .bind(sku)
        .bind(10.0)
        .bind(if sku == "COMP" { 100 } else { 0 })
        .execute(&mut *conn)
        .await
        .unwrap();
    }
    sqlx::query(
        "INSERT INTO product_compositions \
         (id, parent_product_id, component_product_id, quantity, scrap_percentage, uom_id) \
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(uuid::Uuid::now_v7().to_string())
    .bind(&parent_id)
    .bind(&component_id)
    .bind("2.00")
    .bind("5.00")
    .bind(&uom_id)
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
                "product_id": parent_id,
                "batch_number": "BATCH-BOM",
                "quantity_planned": 5,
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
    let batch_id = json["data"]["id"].as_str().unwrap();

    let req = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/inventory/production-batches/{}/status",
            batch_id
        ))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"status":"completed","quantity_produced":3}).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let mut conn = pool.acquire().await.unwrap();
    let comp_stock: i32 = sqlx::query_scalar("SELECT stock_quantity FROM products WHERE id = ?")
        .bind(&component_id)
        .fetch_one(&mut *conn)
        .await
        .unwrap();
    let parent_stock: i32 = sqlx::query_scalar("SELECT stock_quantity FROM products WHERE id = ?")
        .bind(&parent_id)
        .fetch_one(&mut *conn)
        .await
        .unwrap();
    drop(conn);
    assert_eq!(comp_stock, 100 - 6);
    assert_eq!(parent_stock, 3);
}
