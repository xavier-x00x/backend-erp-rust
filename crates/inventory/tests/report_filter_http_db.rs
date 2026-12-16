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
        "DELETE FROM production_batch_outputs",
        "DELETE FROM production_batches",
        "DELETE FROM production_plans",
        "DELETE FROM stock_transfer_items",
        "DELETE FROM stock_transfers",
        "DELETE FROM stock_transfer_plannings",
        "DELETE FROM work_centers",
        "DELETE FROM pos_invoice_items",
        "DELETE FROM pos_invoices",
        "DELETE FROM stock_disposals",
        "DELETE FROM stock_adjustments",
        "DELETE FROM stock_opnames",
        "DELETE FROM inventory_stocks",
        "DELETE FROM products",
        "DELETE FROM categories",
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

async fn seed_warehouse(pool: &MySqlPool) -> String {
    let wh_id = Uuid::now_v7().to_string();
    sqlx::query(
        "INSERT INTO warehouses (id, store_id, code, name, is_active) VALUES (?, NULL, ?, ?, ?)",
    )
    .bind(&wh_id)
    .bind("W1")
    .bind("W1")
    .bind(true)
    .execute(pool)
    .await
    .unwrap();
    wh_id
}

async fn seed_product(pool: &MySqlPool, sku: &str, qty: i32) -> String {
    let product_id = Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO products (id, sku, name, price) VALUES (?, ?, ?, ?)")
        .bind(&product_id)
        .bind(sku)
        .bind(sku)
        .bind(10.0)
        .execute(pool)
        .await
        .unwrap();
    let wh_id: String = sqlx::query_scalar("SELECT id FROM warehouses LIMIT 1")
        .fetch_one(pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO inventory_stocks (id, warehouse_id, product_id, quantity, average_buy_price) \
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(Uuid::now_v7().to_string())
    .bind(&wh_id)
    .bind(&product_id)
    .bind(qty)
    .bind("5.00")
    .execute(pool)
    .await
    .unwrap();
    product_id
}

async fn get_json(app: &axum::Router, uri: &str) -> (StatusCode, serde_json::Value) {
    let req = Request::builder()
        .method("GET")
        .uri(uri)
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let value = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
    (status, value)
}

async fn seed_disposal(
    pool: &MySqlPool,
    warehouse_id: &str,
    product_id: &str,
    qty: i32,
    status: &str,
    date: &str,
    reference: &str,
) {
    sqlx::query(
        "INSERT INTO stock_disposals (id, warehouse_id, product_id, quantity, reason, \
         reference_number, notes, status, disposal_date) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(Uuid::now_v7().to_string())
    .bind(warehouse_id)
    .bind(product_id)
    .bind(qty)
    .bind("rusak")
    .bind(reference)
    .bind("")
    .bind(status)
    .bind(format!("{date} 10:00:00"))
    .execute(pool)
    .await
    .unwrap();
}

async fn seed_plan(pool: &MySqlPool, wh_id: &str, product_id: &str, name: &str, status: &str) {
    let wc_id = Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO work_centers (id, name, code, is_active) VALUES (?, ?, ?, ?)")
        .bind(&wc_id)
        .bind("WC")
        .bind(Uuid::now_v7().to_string())
        .bind(true)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO production_plans (id, warehouse_id, work_center_id, product_id, product_name, \
         uom_id, uom_code, produce_qty, recommended_produce_qty, calculated_date, status) \
         VALUES (?, ?, ?, ?, ?, (SELECT id FROM uoms LIMIT 1), 'PCS', 1, 1, NOW(6), ?)",
    )
    .bind(Uuid::now_v7().to_string())
    .bind(wh_id)
    .bind(&wc_id)
    .bind(product_id)
    .bind(name)
    .bind(status)
    .execute(pool)
    .await
    .unwrap();
}

#[tokio::test]
#[serial]
async fn document_lists_filter_and_paginate() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let wh_id = seed_warehouse(&pool).await;
    let product_id = seed_product(&pool, "P1", 10).await;
    sqlx::query("INSERT INTO uoms (id, code, name) VALUES (?, ?, ?)")
        .bind(Uuid::now_v7().to_string())
        .bind("PCS")
        .bind("Pieces")
        .execute(&pool)
        .await
        .unwrap();

    seed_plan(&pool, &wh_id, &product_id, "Roti Cokelat", "PENDING").await;
    seed_plan(&pool, &wh_id, &product_id, "Roti Cokelat", "APPROVED").await;
    seed_plan(&pool, &wh_id, &product_id, "Roti Keju", "PENDING").await;

    let app = router().with_state(AppState::new(pool.clone(), config()));
    let (status, body) = get_json(&app, "/api/v1/inventory/production-plans?status=PENDING").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"].as_array().unwrap().len(), 2);
    assert_eq!(body["meta"]["total"], 2);

    let (_, body) = get_json(&app, "/api/v1/inventory/production-plans?product_name=Keju").await;
    assert_eq!(body["data"].as_array().unwrap().len(), 1);

    let (_, body) = get_json(&app, "/api/v1/inventory/production-plans?limit=1&offset=1").await;
    assert_eq!(body["data"].as_array().unwrap().len(), 1);
    assert_eq!(body["meta"]["total"], 3);
    assert_eq!(body["meta"]["page"], 2);
    assert_eq!(body["meta"]["limit"], 1);

    // Daftar surat jalan memakai filter gudang dan status.
    let wh2 = Uuid::now_v7().to_string();
    sqlx::query(
        "INSERT INTO warehouses (id, store_id, code, name, is_active) VALUES (?, NULL, ?, ?, ?)",
    )
    .bind(&wh2)
    .bind("W2")
    .bind("W2")
    .bind(true)
    .execute(&pool)
    .await
    .unwrap();
    for (wh, status_value) in [(&wh_id, "DRAFT"), (&wh2, "SHIPPED")] {
        sqlx::query(
            "INSERT INTO stock_transfers (id, transfer_number, from_warehouse_id, to_warehouse_id, \
             transfer_date, status, created_at) VALUES (?, ?, ?, ?, NOW(6), ?, NOW(6))",
        )
        .bind(Uuid::now_v7().to_string())
        .bind(format!("SJ-{}", Uuid::now_v7()))
        .bind(&wh_id)
        .bind(wh)
        .bind(status_value)
        .execute(&pool)
        .await
        .unwrap();
    }

    let (_, body) = get_json(
        &app,
        &format!("/api/v1/inventory/stock-transfers?warehouse_id={}", wh2),
    )
    .await;
    assert_eq!(body["data"].as_array().unwrap().len(), 1);
    assert_eq!(body["data"][0]["status"], "SHIPPED");

    let (_, body) = get_json(&app, "/api/v1/inventory/stock-transfers?status=DRAFT").await;
    assert_eq!(body["data"].as_array().unwrap().len(), 1);
    assert_eq!(body["meta"]["total"], 1);
}

#[tokio::test]
#[serial]
async fn lists_keep_all_rows_without_limit() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let wh_id = seed_warehouse(&pool).await;
    let product_id = seed_product(&pool, "P1", 10).await;
    sqlx::query("INSERT INTO uoms (id, code, name) VALUES (?, ?, ?)")
        .bind(Uuid::now_v7().to_string())
        .bind("PCS")
        .bind("Pieces")
        .execute(&pool)
        .await
        .unwrap();
    let wc_id = Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO work_centers (id, name, code, is_active) VALUES (?, ?, ?, ?)")
        .bind(&wc_id)
        .bind("WC")
        .bind("WC")
        .bind(true)
        .execute(&pool)
        .await
        .unwrap();

    let mut conn = pool.acquire().await.unwrap();
    for i in 0..55 {
        sqlx::query(
            "INSERT INTO production_plans (id, warehouse_id, work_center_id, product_id, product_name, \
             uom_id, uom_code, produce_qty, recommended_produce_qty, calculated_date, status) \
             VALUES (?, ?, ?, ?, ?, (SELECT id FROM uoms LIMIT 1), 'PCS', 1, 1, NOW(6), 'PENDING')",
        )
        .bind(Uuid::now_v7().to_string())
        .bind(&wh_id)
        .bind(&wc_id)
        .bind(&product_id)
        .bind(format!("Roti {i}"))
        .execute(&mut *conn)
        .await
        .unwrap();
    }
    drop(conn);

    let app = router().with_state(AppState::new(pool.clone(), config()));
    let (status, body) = get_json(&app, "/api/v1/inventory/production-plans").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body["data"].as_array().unwrap().len(),
        55,
        "tanpa limit semua baris dikembalikan"
    );
    assert_eq!(body["meta"]["total"], 55);
    assert_eq!(body["meta"]["limit"], 55);
    assert_eq!(body["meta"]["total_pages"], 1);

    let (_, body) = get_json(&app, "/api/v1/inventory/production-plans?limit=10").await;
    assert_eq!(body["data"].as_array().unwrap().len(), 10);
    assert_eq!(body["meta"]["total_pages"], 6);
}

#[tokio::test]
#[serial]
async fn list_filter_indexes_exist() {
    let pool = test_pool().await;
    let index_names: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT index_name FROM information_schema.statistics \
         WHERE table_schema = DATABASE() AND table_name IN \
         ('production_plans', 'stock_transfer_plannings', 'stock_transfers')",
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    for expected in [
        "idx_pp_status_date",
        "idx_pp_date",
        "idx_stp_status_date",
        "idx_st_status_date",
        "idx_st_from_date",
        "idx_st_to_date",
    ] {
        assert!(
            index_names.iter().any(|v| v == expected),
            "indeks {expected} belum ada: {index_names:?}"
        );
    }
}

#[tokio::test]
#[serial]
async fn stock_movement_uses_business_date_status_and_filters() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let wh_id = seed_warehouse(&pool).await;
    let product_id = seed_product(&pool, "P1", 10).await;
    let app = router().with_state(AppState::new(pool.clone(), config()));

    seed_disposal(
        &pool,
        &wh_id,
        &product_id,
        2,
        "POSTED",
        "2026-06-10",
        "DSP-1",
    )
    .await;
    seed_disposal(
        &pool,
        &wh_id,
        &product_id,
        99,
        "DRAFT",
        "2026-06-11",
        "DSP-DRAFT",
    )
    .await;
    seed_disposal(
        &pool,
        &wh_id,
        &product_id,
        50,
        "POSTED",
        "2026-03-01",
        "DSP-OLD",
    )
    .await;

    let base = format!(
        "/api/v1/inventory/reports/stock-movement?warehouse_id={}&product_id={}&start_date=2026-06-01&end_date=2026-06-30",
        wh_id, product_id
    );
    let (status, body) = get_json(&app, &base).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let movements = body["data"]["movements"].as_array().unwrap();
    assert_eq!(movements.len(), 1, "hanya transaksi POSTED di periode");
    assert_eq!(movements[0]["document_number"], "DSP-1");
    assert_eq!(
        &movements[0]["movement_date"].as_str().unwrap()[..10],
        "2026-06-10"
    );

    let (_, body) = get_json(&app, &format!("{base}&movement_type=STOCK_ADJUSTMENT")).await;
    assert_eq!(body["data"]["movements"].as_array().unwrap().len(), 0);

    let (_, body) = get_json(&app, &format!("{base}&document_number=DSP")).await;
    assert_eq!(body["data"]["movements"].as_array().unwrap().len(), 1);

    let (_, body) = get_json(&app, &format!("{base}&document_number=Lain")).await;
    assert_eq!(body["data"]["movements"].as_array().unwrap().len(), 0);

    let (_, body) = get_json(&app, &format!("{base}&limit=1&offset=1")).await;
    assert_eq!(body["data"]["movements"].as_array().unwrap().len(), 0);
}

#[tokio::test]
#[serial]
async fn low_stock_rejects_non_positive_threshold() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_warehouse(&pool).await;
    let app = router().with_state(AppState::new(pool.clone(), config()));

    let (status, _) = get_json(&app, "/api/v1/inventory/reports/low-stock?threshold=0").await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = get_json(&app, "/api/v1/inventory/reports/low-stock?threshold=-5").await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
#[serial]
async fn stock_valuation_filters_status_and_paginates() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_warehouse(&pool).await;
    seed_product(&pool, "P-LOW", 5).await;
    seed_product(&pool, "P-HIGH", 50).await;
    let app = router().with_state(AppState::new(pool.clone(), config()));

    let (status, body) = get_json(
        &app,
        "/api/v1/inventory/reports/stock-valuation?stock_status=LOW_STOCK",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let items = body["data"]["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["stock_status"], "LOW_STOCK");

    let (_, body) = get_json(
        &app,
        "/api/v1/inventory/reports/stock-valuation?limit=1&offset=1",
    )
    .await;
    assert_eq!(body["data"]["items"].as_array().unwrap().len(), 1);
    assert_eq!(body["data"]["total_sku_count"], 2);
}

#[tokio::test]
#[serial]
async fn dead_stock_uses_invoice_date_and_paid_status() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_warehouse(&pool).await;
    let sold_product = seed_product(&pool, "SOLD", 10).await;
    let void_product = seed_product(&pool, "VOID", 10).await;
    let open_product = seed_product(&pool, "OPEN", 10).await;

    // Pemasangan langsung: data POS tidak perlu melewati alur sales di uji ini.
    let mut conn = pool.acquire().await.unwrap();
    sqlx::query("SET FOREIGN_KEY_CHECKS = 0")
        .execute(&mut *conn)
        .await
        .unwrap();
    for (invoice_status, product_id) in [
        ("PAID", &sold_product),
        ("void", &void_product),
        ("open", &open_product),
    ] {
        let invoice_id = Uuid::now_v7().to_string();
        sqlx::query(
            "INSERT INTO pos_invoices (id, pos_session_id, subtotal, total_amount, invoice_date, status) \
             VALUES (?, ?, ?, ?, NOW(6), ?)",
        )
        .bind(&invoice_id)
        .bind(Uuid::now_v7().to_string())
        .bind("100.00")
        .bind("100.00")
        .bind(invoice_status)
        .execute(&mut *conn)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO pos_invoice_items (id, pos_invoice_id, product_id, quantity, unit_price, total_price) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(Uuid::now_v7().to_string())
        .bind(&invoice_id)
        .bind(product_id)
        .bind(3)
        .bind("10.00")
        .bind("30.00")
        .execute(&mut *conn)
        .await
        .unwrap();
    }
    sqlx::query("SET FOREIGN_KEY_CHECKS = 1")
        .execute(&mut *conn)
        .await
        .unwrap();
    drop(conn);

    let app = router().with_state(AppState::new(pool.clone(), config()));
    let (status, body) = get_json(
        &app,
        "/api/v1/inventory/reports/dead-stock?inactive_days=30",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let items = body["data"]["items"].as_array().unwrap();
    let sold = items
        .iter()
        .find(|i| i["product_id"] == sold_product.as_str());
    if let Some(item) = sold {
        assert_eq!(
            item["total_qty_sold_in_period"], "3.000",
            "invoice PAID terbaca"
        );
        assert_ne!(item["classification"], "DEAD_STOCK");
    }
    let voided = items
        .iter()
        .find(|i| i["product_id"] == void_product.as_str())
        .expect("invoice void tidak dihitung");
    assert_eq!(voided["classification"], "DEAD_STOCK");

    let opened = items
        .iter()
        .find(|i| i["product_id"] == open_product.as_str())
        .expect("status open tidak termasuk status laku");
    assert_eq!(
        opened["classification"], "DEAD_STOCK",
        "hanya PAID/COMPLETED yang dihitung"
    );

    let (_, body) = get_json(
        &app,
        &format!(
            "/api/v1/inventory/reports/dead-stock?product_id={}&limit=1",
            void_product
        ),
    )
    .await;
    let items = body["data"]["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["product_id"], void_product.as_str());
}
