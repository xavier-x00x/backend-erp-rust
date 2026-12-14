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
        "DELETE FROM production_batch_outputs",
        "DELETE FROM production_batches",
        "DELETE FROM production_plans",
        "DELETE FROM number_sequences",
        "DELETE FROM work_centers",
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
    let warehouse_id = uuid::Uuid::now_v7().to_string();
    let parent_id = uuid::Uuid::now_v7().to_string();
    let component_id = uuid::Uuid::now_v7().to_string();
    let uom_id = uuid::Uuid::now_v7().to_string();
    let mut conn = pool.acquire().await.expect("conn");
    sqlx::query("INSERT INTO warehouses (id, name, code) VALUES (?, ?, ?)")
        .bind(&warehouse_id)
        .bind("Gudang BOM")
        .bind("WH-BOM")
        .execute(&mut *conn)
        .await
        .unwrap();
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
        .bind(0)
        .execute(&mut *conn)
        .await
        .unwrap();
    }
    sqlx::query(
        "INSERT INTO inventory_stocks (id, warehouse_id, product_id, quantity, average_buy_price) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(uuid::Uuid::now_v7().to_string())
    .bind(&warehouse_id)
    .bind(&component_id)
    .bind("100")
    .bind("0")
    .execute(&mut *conn)
    .await
    .unwrap();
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
                "quantity_produced": 0,
                "warehouse_id": warehouse_id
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
    drop(conn);
    let comp_stock: bigdecimal::BigDecimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(quantity), 0) FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
    )
    .bind(&warehouse_id)
    .bind(&component_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let parent_stock: bigdecimal::BigDecimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(quantity), 0) FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
    )
    .bind(&warehouse_id)
    .bind(&parent_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(comp_stock.to_string(), "93.700");
    assert_eq!(parent_stock.to_string(), "3.000");
}

#[tokio::test]
#[serial]
async fn production_batch_completion_processes_all_outputs() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let warehouse_id = uuid::Uuid::now_v7().to_string();
    let work_center_id = uuid::Uuid::now_v7().to_string();
    let p1 = uuid::Uuid::now_v7().to_string();
    let p2 = uuid::Uuid::now_v7().to_string();
    let c1 = uuid::Uuid::now_v7().to_string();
    let c2 = uuid::Uuid::now_v7().to_string();
    let uom_id = uuid::Uuid::now_v7().to_string();

    sqlx::query(
        "INSERT INTO warehouses (id, store_id, code, name, is_active) VALUES (?, NULL, ?, ?, ?)",
    )
    .bind(&warehouse_id)
    .bind("W1")
    .bind("W1")
    .bind(true)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO work_centers (id, name, code, is_active) VALUES (?, ?, ?, ?)")
        .bind(&work_center_id)
        .bind("WC1")
        .bind("WC1")
        .bind(true)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO uoms (id, code, name) VALUES (?, ?, ?)")
        .bind(&uom_id)
        .bind("PCS")
        .bind("Pieces")
        .execute(&pool)
        .await
        .unwrap();
    for (id, sku, stock) in [
        (&p1, "P1", 0),
        (&p2, "P2", 0),
        (&c1, "C1", 100),
        (&c2, "C2", 50),
    ] {
        sqlx::query(
            "INSERT INTO products (id, sku, name, price, stock_quantity) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(sku)
        .bind(sku)
        .bind(10.0)
        .bind(stock)
        .execute(&pool)
        .await
        .unwrap();
    }
    for (id, stock) in [(&c1, 100), (&c2, 50)] {
        sqlx::query(
            "INSERT INTO inventory_stocks (id, warehouse_id, product_id, quantity) VALUES (?, ?, ?, ?)",
        )
        .bind(uuid::Uuid::now_v7().to_string())
        .bind(&warehouse_id)
        .bind(id)
        .bind(stock)
        .execute(&pool)
        .await
        .unwrap();
    }
    for (parent, component, qty) in [(&p1, &c1, "2.00"), (&p2, &c2, "1.00")] {
        sqlx::query(
            "INSERT INTO product_compositions \
             (id, parent_product_id, component_product_id, quantity, scrap_percentage, uom_id) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(uuid::Uuid::now_v7().to_string())
        .bind(parent)
        .bind(component)
        .bind(qty)
        .bind("0.00")
        .bind(&uom_id)
        .execute(&pool)
        .await
        .unwrap();
    }
    let mut plan_ids = Vec::new();
    for (product, qty) in [(&p1, "5.00"), (&p2, "3.00")] {
        let id = uuid::Uuid::now_v7().to_string();
        sqlx::query(
            "INSERT INTO production_plans (id, warehouse_id, work_center_id, product_id, product_name, \
             uom_id, uom_code, produce_qty, recommended_produce_qty, calculated_date) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, NOW(6))",
        )
        .bind(&id)
        .bind(&warehouse_id)
        .bind(&work_center_id)
        .bind(product)
        .bind(product)
        .bind(&uom_id)
        .bind("PCS")
        .bind(qty)
        .bind(qty)
        .execute(&pool)
        .await
        .unwrap();
        plan_ids.push(id);
    }

    let app = router().with_state(AppState::new(pool.clone(), config()));
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/inventory/production-plans/approve")
        .header("content-type", "application/json")
        .body(Body::from(json!({"plan_ids": plan_ids}).to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let batch_ids = json["data"].as_array().unwrap();
    assert_eq!(batch_ids.len(), 1, "satu batch per gudang dan work center");
    let batch_id = batch_ids[0].as_str().unwrap().to_string();

    let req = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/inventory/production-batches/{}/status",
            batch_id
        ))
        .header("content-type", "application/json")
        .body(Body::from(json!({"status":"completed"}).to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // Output produksi masuk ke `inventory_stocks` (sumber kebenaran).
    for (id, expected) in [(&p1, 5), (&p2, 3)] {
        let stock: BigDecimal = sqlx::query_scalar(
            "SELECT quantity FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
        )
        .bind(&warehouse_id)
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(stock, BigDecimal::from(expected), "stok produk {id}");
    }
    // Bahan sekarang masuk `inventory_stocks` (sumber kebenaran).
    for (id, expected) in [(&c1, 100 - 10), (&c2, 50 - 3)] {
        let stock: BigDecimal = sqlx::query_scalar(
            "SELECT quantity FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
        )
        .bind(&warehouse_id)
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(stock, BigDecimal::from(expected), "stok bahan {id}");
    }
}

#[tokio::test]
#[serial]
async fn production_batch_completion_uses_requested_quantity_for_all_outputs() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let warehouse_id = uuid::Uuid::now_v7().to_string();
    let work_center_id = uuid::Uuid::now_v7().to_string();
    let p1 = uuid::Uuid::now_v7().to_string();
    let p2 = uuid::Uuid::now_v7().to_string();
    let uom_id = uuid::Uuid::now_v7().to_string();

    sqlx::query(
        "INSERT INTO warehouses (id, store_id, code, name, is_active) VALUES (?, NULL, ?, ?, ?)",
    )
    .bind(&warehouse_id)
    .bind("W1")
    .bind("W1")
    .bind(true)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO work_centers (id, name, code, is_active) VALUES (?, ?, ?, ?)")
        .bind(&work_center_id)
        .bind("WC1")
        .bind("WC1")
        .bind(true)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO uoms (id, code, name) VALUES (?, ?, ?)")
        .bind(&uom_id)
        .bind("PCS")
        .bind("Pieces")
        .execute(&pool)
        .await
        .unwrap();
    for (id, sku) in [(&p1, "P1"), (&p2, "P2")] {
        sqlx::query(
            "INSERT INTO products (id, sku, name, price, stock_quantity) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(sku)
        .bind(sku)
        .bind(10.0)
        .bind(0)
        .execute(&pool)
        .await
        .unwrap();
    }
    let mut plan_ids = Vec::new();
    for (product, qty) in [(&p1, "5.00"), (&p2, "3.00")] {
        let id = uuid::Uuid::now_v7().to_string();
        sqlx::query(
            "INSERT INTO production_plans (id, warehouse_id, work_center_id, product_id, product_name, \
             uom_id, uom_code, produce_qty, recommended_produce_qty, calculated_date) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, NOW(6))",
        )
        .bind(&id)
        .bind(&warehouse_id)
        .bind(&work_center_id)
        .bind(product)
        .bind(product)
        .bind(&uom_id)
        .bind("PCS")
        .bind(qty)
        .bind(qty)
        .execute(&pool)
        .await
        .unwrap();
        plan_ids.push(id);
    }

    let app = router().with_state(AppState::new(pool.clone(), config()));
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/inventory/production-plans/approve")
        .header("content-type", "application/json")
        .body(Body::from(json!({"plan_ids": plan_ids}).to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let batch_id = json["data"][0].as_str().unwrap().to_string();

    // Rencana total 8, tetapi hanya 4 yang benar-benar diproduksi.
    let req = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/inventory/production-batches/{}/status",
            batch_id
        ))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"status":"completed","quantity_produced":4}).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let stock1: BigDecimal = sqlx::query_scalar(
        "SELECT quantity FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
    )
    .bind(&warehouse_id)
    .bind(&p1)
    .fetch_one(&pool)
    .await
    .unwrap();
    let stock2: BigDecimal = sqlx::query_scalar(
        "SELECT quantity FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
    )
    .bind(&warehouse_id)
    .bind(&p2)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        &stock1 + &stock2,
        BigDecimal::from(4),
        "stok memakai jumlah yang dikirim"
    );
    assert!(stock1 > 0 && stock2 > 0, "semua output tetap diproses");
    assert_eq!(stock1, "2.5".parse::<BigDecimal>().unwrap());
    assert_eq!(stock2, "1.5".parse::<BigDecimal>().unwrap());

    let header_qty: i32 = sqlx::query_scalar(
        "SELECT CAST(quantity_produced AS SIGNED) FROM production_batches WHERE id = ?",
    )
    .bind(&batch_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(header_qty, 4);

    // Hasil pembagian tersimpan di actual_qty tiap output.
    let outputs: Vec<(String, BigDecimal)> = sqlx::query_as(
        "SELECT product_id, actual_qty FROM production_batch_outputs WHERE batch_id = ?",
    )
    .bind(&batch_id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(outputs.len(), 2);
    let actual_total: BigDecimal = outputs
        .iter()
        .fold(BigDecimal::from(0), |acc, (_, qty)| acc + qty);
    assert_eq!(
        actual_total,
        BigDecimal::from(4),
        "total actual_qty sama dengan jumlah kiriman"
    );
    for (product_id, actual_qty) in &outputs {
        let stock: BigDecimal = sqlx::query_scalar(
            "SELECT quantity FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
        )
        .bind(&warehouse_id)
        .bind(product_id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(actual_qty, &stock, "actual_qty output {product_id} dipakai");
    }
}

// Batch dengan gudang menyimpan hasil produksi pecahan apa adanya.
#[tokio::test]
#[serial]
async fn production_batch_completion_keeps_fractional_stock_in_inventory() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let warehouse_id = uuid::Uuid::now_v7().to_string();
    let work_center_id = uuid::Uuid::now_v7().to_string();
    let product_id = uuid::Uuid::now_v7().to_string();
    let uom_id = uuid::Uuid::now_v7().to_string();

    sqlx::query(
        "INSERT INTO warehouses (id, store_id, code, name, is_active) VALUES (?, NULL, ?, ?, ?)",
    )
    .bind(&warehouse_id)
    .bind("W1")
    .bind("W1")
    .bind(true)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO work_centers (id, name, code, is_active) VALUES (?, ?, ?, ?)")
        .bind(&work_center_id)
        .bind("WC1")
        .bind("WC1")
        .bind(true)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO uoms (id, code, name) VALUES (?, ?, ?)")
        .bind(&uom_id)
        .bind("PCS")
        .bind("Pieces")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO products (id, sku, name, price, stock_quantity) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&product_id)
    .bind("P1")
    .bind("P1")
    .bind(10.0)
    .bind(0)
    .execute(&pool)
    .await
    .unwrap();
    let plan_id = uuid::Uuid::now_v7().to_string();
    sqlx::query(
        "INSERT INTO production_plans (id, warehouse_id, work_center_id, product_id, product_name, \
         uom_id, uom_code, produce_qty, recommended_produce_qty, calculated_date) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, NOW(6))",
    )
    .bind(&plan_id)
    .bind(&warehouse_id)
    .bind(&work_center_id)
    .bind(&product_id)
    .bind("P1")
    .bind(&uom_id)
    .bind("PCS")
    .bind("2.75")
    .bind("2.75")
    .execute(&pool)
    .await
    .unwrap();

    let app = router().with_state(AppState::new(pool.clone(), config()));
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/inventory/production-plans/approve")
        .header("content-type", "application/json")
        .body(Body::from(json!({"plan_ids": [plan_id]}).to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let batch_id = json["data"][0].as_str().unwrap().to_string();

    let req = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/inventory/production-batches/{}/status",
            batch_id
        ))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"status":"completed","quantity_produced":2.75}).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let stock: BigDecimal = sqlx::query_scalar(
        "SELECT quantity FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
    )
    .bind(&warehouse_id)
    .bind(&product_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(stock, "2.75".parse::<BigDecimal>().unwrap());
}
