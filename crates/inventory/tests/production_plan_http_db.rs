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

async fn reset_all(pool: &MySqlPool) {
    let mut conn = pool.acquire().await.expect("conn");
    sqlx::query("SET FOREIGN_KEY_CHECKS = 0")
        .execute(&mut *conn)
        .await
        .expect("matikan FK");
    for sql in [
        "DELETE FROM production_plans",
        "DELETE FROM store_product_assortments",
        "DELETE FROM product_compositions",
        "DELETE FROM inventory_stocks",
        "DELETE FROM warehouses",
        "DELETE FROM stores",
        "DELETE FROM products",
        "DELETE FROM uoms",
        "DELETE FROM work_centers",
    ] {
        sqlx::query(sql).execute(&mut *conn).await.expect("reset");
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

#[tokio::test]
#[serial]
async fn production_plan_calculate_and_pending_ok() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let work_center_id = uuid::Uuid::now_v7().to_string();
    let bom_work_center_id = uuid::Uuid::now_v7().to_string();
    let store_id = uuid::Uuid::now_v7().to_string();
    let other_store_id = uuid::Uuid::now_v7().to_string();
    let warehouse_id = uuid::Uuid::now_v7().to_string();
    let parent_product_id = uuid::Uuid::now_v7().to_string();
    let component_product_id = uuid::Uuid::now_v7().to_string();
    let deleted_parent_product_id = uuid::Uuid::now_v7().to_string();
    let deleted_component_product_id = uuid::Uuid::now_v7().to_string();
    let uom_id = uuid::Uuid::now_v7().to_string();

    let mut conn = pool.acquire().await.expect("conn");
    for (id, code) in [(&work_center_id, "WC1"), (&bom_work_center_id, "WC2")] {
        sqlx::query("INSERT INTO work_centers (id, name, code, is_active) VALUES (?, ?, ?, ?)")
            .bind(id)
            .bind(code)
            .bind(code)
            .bind(true)
            .execute(&mut *conn)
            .await
            .unwrap();
    }
    for (id, code) in [(&store_id, "S1"), (&other_store_id, "S2")] {
        sqlx::query("INSERT INTO stores (id, code, name, is_active) VALUES (?, ?, ?, ?)")
            .bind(id)
            .bind(code)
            .bind(code)
            .bind(true)
            .execute(&mut *conn)
            .await
            .unwrap();
    }
    sqlx::query(
        "INSERT INTO warehouses (id, store_id, code, name, is_active) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&warehouse_id)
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
    for (id, sku) in [
        (&parent_product_id, "P1"),
        (&component_product_id, "C1"),
        (&deleted_parent_product_id, "P2"),
        (&deleted_component_product_id, "C2"),
    ] {
        sqlx::query(
            "INSERT INTO products (id, sku, name, price, is_active) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(sku)
        .bind("Product")
        .bind(10.0)
        .bind(true)
        .execute(&mut *conn)
        .await
        .unwrap();
    }
    sqlx::query(
        "INSERT INTO product_compositions \
         (id, parent_product_id, component_product_id, quantity, scrap_percentage, uom_id, work_center_id) \
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(uuid::Uuid::now_v7().to_string())
    .bind(&parent_product_id)
    .bind(&component_product_id)
    .bind("1.00")
    .bind("0.00")
    .bind(&uom_id)
    .bind(&bom_work_center_id)
    .execute(&mut *conn)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO product_compositions \
         (id, parent_product_id, component_product_id, quantity, scrap_percentage, uom_id, work_center_id, deleted_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, NOW(6))",
    )
    .bind(uuid::Uuid::now_v7().to_string())
    .bind(&deleted_parent_product_id)
    .bind(&deleted_component_product_id)
    .bind("1.00")
    .bind("0.00")
    .bind(&uom_id)
    .bind(&work_center_id)
    .execute(&mut *conn)
    .await
    .unwrap();
    let stock_id = uuid::Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO inventory_stocks (id, warehouse_id, product_id, quantity, average_buy_price) VALUES (?, ?, ?, ?, ?)")
        .bind(&stock_id)
        .bind(&warehouse_id)
        .bind(&parent_product_id)
        .bind(0)
        .bind("5.00")
        .execute(&mut *conn)
        .await
        .unwrap();
    for (id, store, source, avg, safety, maxq) in [
        (
            uuid::Uuid::now_v7().to_string(),
            &other_store_id,
            "PRODUCTION",
            "99.00",
            "88.00",
            "77.00",
        ),
        (
            uuid::Uuid::now_v7().to_string(),
            &store_id,
            "SUPPLIER",
            "55.00",
            "44.00",
            "33.00",
        ),
        (
            uuid::Uuid::now_v7().to_string(),
            &store_id,
            "PRODUCTION",
            "2.00",
            "1.00",
            "10.00",
        ),
    ] {
        sqlx::query("INSERT INTO store_product_assortments (id, store_id, product_id, supply_source, average_daily_sales, safety_stock_qty, max_stock_qty) VALUES (?, ?, ?, ?, ?, ?, ?)")
            .bind(&id)
            .bind(store)
            .bind(&parent_product_id)
            .bind(source)
            .bind(avg)
            .bind(safety)
            .bind(maxq)
            .execute(&mut *conn)
            .await
            .unwrap();
    }
    drop(conn);

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/inventory/production-plans/calculate")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"warehouse_id": warehouse_id, "force_recal": true}).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(
        status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&bytes)
    );

    let req = Request::builder()
        .method("GET")
        .uri(format!(
            "/api/v1/inventory/production-plans/pending?warehouse_id={}",
            warehouse_id
        ))
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let items = value["data"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["product_id"], parent_product_id);
    assert_eq!(items[0]["work_center_id"], bom_work_center_id);

    let (avg, safety, maxq): (BigDecimal, BigDecimal, BigDecimal) = sqlx::query_as(
        "SELECT average_daily_sales, safety_stock, max_stock_qty \
         FROM production_plans WHERE warehouse_id = ? AND product_id = ?",
    )
    .bind(&warehouse_id)
    .bind(&parent_product_id)
    .fetch_one(&pool)
    .await
    .expect("rencana produksi tersimpan");
    assert_eq!(avg, "2.00".parse::<BigDecimal>().unwrap());
    assert_eq!(safety, "1.00".parse::<BigDecimal>().unwrap());
    assert_eq!(maxq, "10.00".parse::<BigDecimal>().unwrap());
}

// Go memakai stok fisik (quantity), bukan quantity - reserved_qty.
#[tokio::test]
#[serial]
async fn production_plan_stock_ignores_reserved_qty() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let store_id = uuid::Uuid::now_v7().to_string();
    let warehouse_id = uuid::Uuid::now_v7().to_string();
    let work_center_id = uuid::Uuid::now_v7().to_string();
    let product_id = uuid::Uuid::now_v7().to_string();
    let component_id = uuid::Uuid::now_v7().to_string();
    let uom_id = uuid::Uuid::now_v7().to_string();

    let mut conn = pool.acquire().await.expect("conn");
    sqlx::query("INSERT INTO work_centers (id, name, code, is_active) VALUES (?, ?, ?, ?)")
        .bind(&work_center_id)
        .bind("WC1")
        .bind("WC1")
        .bind(true)
        .execute(&mut *conn)
        .await
        .unwrap();
    sqlx::query("INSERT INTO stores (id, code, name, is_active) VALUES (?, ?, ?, ?)")
        .bind(&store_id)
        .bind("S1")
        .bind("S1")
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
    for (id, sku) in [(&product_id, "P1"), (&component_id, "C1")] {
        sqlx::query(
            "INSERT INTO products (id, sku, name, price, is_active) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(sku)
        .bind("Product")
        .bind(10.0)
        .bind(true)
        .execute(&mut *conn)
        .await
        .unwrap();
    }
    sqlx::query(
        "INSERT INTO product_compositions \
         (id, parent_product_id, component_product_id, quantity, scrap_percentage, uom_id, work_center_id) \
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(uuid::Uuid::now_v7().to_string())
    .bind(&product_id)
    .bind(&component_id)
    .bind("1.00")
    .bind("0.00")
    .bind(&uom_id)
    .bind(&work_center_id)
    .execute(&mut *conn)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO inventory_stocks (id, warehouse_id, product_id, quantity, reserved_qty, average_buy_price) \
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(uuid::Uuid::now_v7().to_string())
    .bind(&warehouse_id)
    .bind(&product_id)
    .bind(7)
    .bind(5)
    .bind("5.00")
    .execute(&mut *conn)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO store_product_assortments \
         (id, store_id, product_id, supply_source, average_daily_sales, safety_stock_qty, max_stock_qty) \
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(uuid::Uuid::now_v7().to_string())
    .bind(&store_id)
    .bind(&product_id)
    .bind("PRODUCTION")
    .bind("2.00")
    .bind("10.00")
    .bind("100.00")
    .execute(&mut *conn)
    .await
    .unwrap();
    drop(conn);

    let app = router().with_state(AppState::new(pool.clone(), config()));
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/inventory/production-plans/calculate")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"warehouse_id": warehouse_id, "force_recal": true}).to_string(),
        ))
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(
        status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&bytes)
    );

    let current_stock: BigDecimal = sqlx::query_scalar(
        "SELECT current_stock FROM production_plans WHERE warehouse_id = ? AND product_id = ?",
    )
    .bind(&warehouse_id)
    .bind(&product_id)
    .fetch_one(&pool)
    .await
    .expect("rencana produksi tersimpan");
    assert_eq!(
        current_stock,
        "7.00".parse::<BigDecimal>().unwrap(),
        "reserved_qty tidak boleh mengurangi stok rencana produksi"
    );
}

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL).await.expect("db")
}
