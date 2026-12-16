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
    sqlx::query("SET FOREIGN_KEY_CHECKS = 0")
        .execute(&mut *conn)
        .await
        .expect("matikan FK");
    for sql in [
        "DELETE FROM production_batch_outputs",
        "DELETE FROM production_batches",
        "DELETE FROM production_plans",
        "DELETE FROM stock_transfer_items",
        "DELETE FROM stock_transfers",
        "DELETE FROM stock_transfer_plannings",
        "DELETE FROM inventory_stocks",
        "DELETE FROM warehouses",
        "DELETE FROM stores",
        "DELETE FROM products",
        "DELETE FROM uoms",
        "DELETE FROM work_centers",
        "DELETE FROM number_sequences",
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

async fn insert_warehouse(pool: &MySqlPool, id: &str, store_id: Option<&str>, code: &str) {
    sqlx::query(
        "INSERT INTO warehouses (id, store_id, code, name, is_active) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(store_id)
    .bind(code)
    .bind(code)
    .bind(true)
    .execute(pool)
    .await
    .expect("gudang");
}

async fn insert_product(pool: &MySqlPool, id: &str, sku: &str) {
    sqlx::query("INSERT INTO products (id, sku, name, price, is_active) VALUES (?, ?, ?, ?, ?)")
        .bind(id)
        .bind(sku)
        .bind(sku)
        .bind(10.0)
        .bind(true)
        .execute(pool)
        .await
        .expect("produk");
}

async fn insert_production_plan(
    pool: &MySqlPool,
    warehouse_id: &str,
    work_center_id: &str,
    product_id: &str,
    uom_id: &str,
    qty: &str,
) -> String {
    let id = uuid::Uuid::now_v7().to_string();
    sqlx::query(
        "INSERT INTO production_plans (id, warehouse_id, work_center_id, product_id, product_name, \
         uom_id, uom_code, produce_qty, recommended_produce_qty, calculated_date) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, NOW(6))",
    )
    .bind(&id)
    .bind(warehouse_id)
    .bind(work_center_id)
    .bind(product_id)
    .bind(product_id)
    .bind(uom_id)
    .bind("PCS")
    .bind(qty)
    .bind(qty)
    .execute(pool)
    .await
    .expect("rencana produksi");
    id
}

async fn insert_transfer_plan(
    pool: &MySqlPool,
    store_id: &str,
    source_id: &str,
    destination_id: &str,
    product_id: &str,
    uom_id: &str,
    qty: &str,
) -> String {
    let id = uuid::Uuid::now_v7().to_string();
    sqlx::query(
        "INSERT INTO stock_transfer_plannings (id, store_id, destination_warehouse_id, \
         source_warehouse_id, product_id, product_name, uom_id, uom_code, transfer_qty, \
         recommended_transfer_qty, calculated_date) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, NOW(6))",
    )
    .bind(&id)
    .bind(store_id)
    .bind(destination_id)
    .bind(source_id)
    .bind(product_id)
    .bind(product_id)
    .bind(uom_id)
    .bind("PCS")
    .bind(qty)
    .bind(qty)
    .execute(pool)
    .await
    .expect("rencana mutasi DC");
    id
}

async fn post_json(
    app: &axum::Router,
    uri: &str,
    body: serde_json::Value,
) -> (StatusCode, serde_json::Value) {
    let req = Request::builder()
        .method("POST")
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let value = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
    (status, value)
}

#[tokio::test]
#[serial]
async fn approve_production_plan_groups_batch_per_warehouse_and_work_center() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let warehouse_id = uuid::Uuid::now_v7().to_string();
    let wc1 = uuid::Uuid::now_v7().to_string();
    let wc2 = uuid::Uuid::now_v7().to_string();
    let p1 = uuid::Uuid::now_v7().to_string();
    let p2 = uuid::Uuid::now_v7().to_string();
    let p3 = uuid::Uuid::now_v7().to_string();
    let uom_id = uuid::Uuid::now_v7().to_string();

    insert_warehouse(&pool, &warehouse_id, None, "W1").await;
    for (id, code) in [(&wc1, "WC1"), (&wc2, "WC2")] {
        sqlx::query("INSERT INTO work_centers (id, name, code, is_active) VALUES (?, ?, ?, ?)")
            .bind(id)
            .bind(code)
            .bind(code)
            .bind(true)
            .execute(&pool)
            .await
            .expect("work center");
    }
    for (id, sku) in [(&p1, "P1"), (&p2, "P2"), (&p3, "P3")] {
        insert_product(&pool, id, sku).await;
    }
    sqlx::query("INSERT INTO uoms (id, code, name) VALUES (?, ?, ?)")
        .bind(&uom_id)
        .bind("PCS")
        .bind("Pieces")
        .execute(&pool)
        .await
        .expect("uom");

    let plan_wc1_p1 =
        insert_production_plan(&pool, &warehouse_id, &wc1, &p1, &uom_id, "5.00").await;
    let plan_wc1_p2 =
        insert_production_plan(&pool, &warehouse_id, &wc1, &p2, &uom_id, "7.00").await;
    let plan_wc2_p3 =
        insert_production_plan(&pool, &warehouse_id, &wc2, &p3, &uom_id, "3.00").await;
    let plan_ids = json!([plan_wc1_p1, plan_wc1_p2, plan_wc2_p3]);

    let app = router().with_state(AppState::new(pool.clone(), config()));
    let (status, body) = post_json(
        &app,
        "/api/v1/inventory/production-plans/approve",
        json!({ "plan_ids": plan_ids }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"].as_array().unwrap().len(), 2, "{body}");

    let batch_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM production_batches")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(batch_count, 2);
    let output_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM production_batch_outputs")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(output_count, 3);
    let wc1_outputs: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM production_batch_outputs o \
         JOIN production_batches b ON b.id = o.batch_id WHERE b.work_center_id = ?",
    )
    .bind(&wc1)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(wc1_outputs, 2);

    let approved: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM production_plans WHERE status = 'APPROVED' \
         AND production_batch_id IS NOT NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(approved, 3);

    // Approve kedua tidak boleh membuat batch baru.
    let (status, _) = post_json(
        &app,
        "/api/v1/inventory/production-plans/approve",
        json!({ "plan_ids": plan_ids }),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let batch_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM production_batches")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(batch_count, 2);
}

#[tokio::test]
#[serial]
async fn approve_stock_transfer_plan_groups_document_per_warehouse_pair() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let store1 = uuid::Uuid::now_v7().to_string();
    let store2 = uuid::Uuid::now_v7().to_string();
    let dc_id = uuid::Uuid::now_v7().to_string();
    let wh1 = uuid::Uuid::now_v7().to_string();
    let wh2 = uuid::Uuid::now_v7().to_string();
    let p1 = uuid::Uuid::now_v7().to_string();
    let p2 = uuid::Uuid::now_v7().to_string();
    let uom_id = uuid::Uuid::now_v7().to_string();

    for (id, code) in [(&store1, "S1"), (&store2, "S2")] {
        sqlx::query("INSERT INTO stores (id, code, name, is_active) VALUES (?, ?, ?, ?)")
            .bind(id)
            .bind(code)
            .bind(code)
            .bind(true)
            .execute(&pool)
            .await
            .expect("toko");
    }
    insert_warehouse(&pool, &dc_id, None, "DC").await;
    insert_warehouse(&pool, &wh1, Some(&store1), "W1").await;
    insert_warehouse(&pool, &wh2, Some(&store2), "W2").await;
    insert_product(&pool, &p1, "P1").await;
    insert_product(&pool, &p2, "P2").await;
    sqlx::query("INSERT INTO uoms (id, code, name) VALUES (?, ?, ?)")
        .bind(&uom_id)
        .bind("PCS")
        .bind("Pieces")
        .execute(&pool)
        .await
        .expect("uom");

    let plan1 = insert_transfer_plan(&pool, &store1, &dc_id, &wh1, &p1, &uom_id, "10.500").await;
    let plan2 = insert_transfer_plan(&pool, &store1, &dc_id, &wh1, &p2, &uom_id, "4.00").await;
    let plan3 = insert_transfer_plan(&pool, &store2, &dc_id, &wh2, &p1, &uom_id, "7.00").await;
    let plan_ids = json!([plan1, plan2, plan3]);

    let app = router().with_state(AppState::new(pool.clone(), config()));
    let (status, body) = post_json(
        &app,
        "/api/v1/inventory/stock-transfer-plans/approve",
        json!({ "plan_ids": plan_ids }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"].as_array().unwrap().len(), 2, "{body}");

    let transfer_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM stock_transfers")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(transfer_count, 2);
    let item_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM stock_transfer_items")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(item_count, 3);
    let wh1_items: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM stock_transfer_items i \
         JOIN stock_transfers t ON t.id = i.transfer_id WHERE t.to_warehouse_id = ?",
    )
    .bind(&wh1)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(wh1_items, 2);
    let fractional_qty: bigdecimal::BigDecimal = sqlx::query_scalar(
        "SELECT i.qty_requested FROM stock_transfer_items i \
         JOIN stock_transfers t ON t.id = i.transfer_id \
         WHERE t.to_warehouse_id = ? AND i.product_id = ?",
    )
    .bind(&wh1)
    .bind(&p1)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        fractional_qty,
        "10.500".parse::<bigdecimal::BigDecimal>().unwrap(),
        "kuantitas pecahan tidak boleh dibulatkan"
    );

    let approved: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM stock_transfer_plannings WHERE status = 'APPROVED' \
         AND stock_transfer_id IS NOT NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(approved, 3);

    // Approve kedua tidak boleh membuat surat jalan baru.
    let (status, _) = post_json(
        &app,
        "/api/v1/inventory/stock-transfer-plans/approve",
        json!({ "plan_ids": plan_ids }),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let transfer_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM stock_transfers")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(transfer_count, 2);
}
