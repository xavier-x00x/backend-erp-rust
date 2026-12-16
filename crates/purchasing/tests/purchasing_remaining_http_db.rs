//! Test HTTP penerimaan langsung, retur pembelian, perencanaan PO, dan laporan.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use bigdecimal::ToPrimitive;
use purchasing::presentation::routes::router;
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
        "DELETE FROM journal_entry_lines WHERE journal_entry_id IN (SELECT id FROM journal_entries WHERE reference_number LIKE 'DGR-%' OR reference_number LIKE 'PR/%')",
        "DELETE FROM journal_entries WHERE reference_number LIKE 'DGR-%' OR reference_number LIKE 'PR/%'",
        "DELETE FROM purchase_order_plannings WHERE 1=1",
        "DELETE FROM purchase_return_items WHERE purchase_return_id IN (SELECT id FROM purchase_returns WHERE return_number LIKE 'PR/%')",
        "DELETE FROM purchase_returns WHERE return_number LIKE 'PR/%'",
        "DELETE FROM purchase_invoice_items WHERE purchase_invoice_id IN (SELECT id FROM purchase_invoices WHERE invoice_number LIKE 'INV-RPT%')",
        "DELETE FROM purchase_invoices WHERE invoice_number LIKE 'INV-RPT%'",
        "DELETE FROM goods_receipt_items WHERE goods_receipt_id IN (SELECT id FROM goods_receipts WHERE reference_number LIKE 'DGR-%')",
        "DELETE FROM goods_receipts WHERE reference_number LIKE 'DGR-%'",
        "DELETE FROM purchase_order_items WHERE purchase_order_id IN (SELECT id FROM purchase_orders WHERE reference_number LIKE 'PO-RPT%')",
        "DELETE FROM purchase_orders WHERE reference_number LIKE 'PO-RPT%'",
        "DELETE FROM product_suppliers WHERE product_id IN (SELECT id FROM products WHERE sku LIKE 'SKU-RPT%')",
        "DELETE FROM suppliers WHERE code LIKE 'SUP-RPT%'",
        "DELETE FROM warehouses WHERE code LIKE 'WH-RPT%'",
        "DELETE FROM stores WHERE code LIKE 'STR-RPT%'",
        "DELETE FROM products WHERE sku LIKE 'SKU-RPT%'",
    ] {
        let _ = sqlx::query(statement).execute(&mut *conn).await;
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

async fn send(app: &Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let builder = Request::builder().method(method).uri(uri);
    let req = match body {
        Some(body) => builder
            .header("content-type", "application/json")
            .body(Body::from(body.to_string())),
        None => builder.body(Body::empty()),
    }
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
async fn purchasing_remaining_http() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router(&state).with_state(state.clone()).layer(axum::middleware::from_fn(|mut req: axum::http::Request<axum::body::Body>, next: axum::middleware::Next| async move {
        req.extensions_mut().insert(shared::middleware::AuthUser { user_id: uuid::Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap(), role: "admin".to_string(), store_id: None });
        next.run(req).await
    }));

    // seed supplier, produk, gudang
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/suppliers",
        Some(json!({ "code": "SUP-RPT-1", "name": "PT Sumber RPT" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let supplier_id = response["data"]["id"].as_str().unwrap().to_string();

    let product_id = uuid::Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO products (id, sku, name) VALUES (?, ?, ?)")
        .bind(&product_id)
        .bind("SKU-RPT-1")
        .bind("Produk RPT")
        .execute(&pool)
        .await
        .expect("seed produk");

    let store_id = uuid::Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO stores (id, name, code) VALUES (?, ?, ?)")
        .bind(&store_id)
        .bind("Toko RPT")
        .bind("STR-RPT-1")
        .execute(&pool)
        .await
        .expect("seed toko");

    let warehouse_id = uuid::Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO warehouses (id, store_id, name, code) VALUES (?, ?, ?, ?)")
        .bind(&warehouse_id)
        .bind(&store_id)
        .bind("Gudang RPT")
        .bind("WH-RPT-1")
        .execute(&pool)
        .await
        .expect("seed gudang");

    // ---------- Direct goods receipt ----------
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipts/direct",
        Some(json!({
            "supplier_id": supplier_id,
            "warehouse_id": warehouse_id,
            "reference_number": "DGR-1",
            "items": [
                { "product_id": product_id, "quantity": 5, "unit_price": "10.00" }
            ]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(response["data"]["purchase_order_id"], Value::Null);
    let dgr_id = response["data"]["id"].as_str().unwrap().to_string();

    // posting menambah stok
    let (status, _) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/goods-receipts/{dgr_id}/post"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let stock: i32 = sqlx::query_scalar::<_, bigdecimal::BigDecimal>(
        "SELECT COALESCE(SUM(quantity), 0) FROM inventory_stocks WHERE product_id = ?",
    )
    .bind(&product_id)
    .fetch_one(&pool)
    .await
    .unwrap()
    .to_i32()
    .unwrap_or(0);
    assert_eq!(stock, 5);

    // ---------- Purchase return ----------
    // Buat PO + GR + invoice untuk retur.
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-orders",
        Some(json!({
            "supplier_id": supplier_id,
            "reference_number": "PO-RPT-1",
            "total_amount": "100.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let po_id = response["data"]["id"].as_str().unwrap().to_string();

    let (status, _) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/purchase-orders/{po_id}/approve"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipts",
        Some(json!({
            "purchase_order_id": po_id,
            "reference_number": "DGR-2",
            "warehouse_id": warehouse_id
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let gr_id = response["data"]["id"].as_str().unwrap().to_string();

    // item GR
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipt-items",
        Some(json!({
            "goods_receipt_id": gr_id,
            "product_id": product_id,
            "quantity": 4,
            "unit_price": "10.00",
            "total_price": "40.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, _) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/goods-receipts/{gr_id}/post"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // invoice
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-invoices",
        Some(json!({
            "purchase_order_id": po_id,
            "supplier_id": supplier_id,
            "invoice_number": "INV-RPT-1",
            "issue_date": "2026-12-01",
            "total_amount": "40.00",
            "tax_amount": "0.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let invoice_id = response["data"]["id"].as_str().unwrap().to_string();

    // retur
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-returns",
        Some(json!({
            "purchase_invoice_id": invoice_id,
            "warehouse_id": warehouse_id,
            "return_date": "2026-12-02",
            "items": [
                { "product_id": product_id, "quantity": 2, "unit_price": "10.00" }
            ]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let return_id = response["data"]["id"].as_str().unwrap().to_string();

    let stock_before: i32 = sqlx::query_scalar::<_, bigdecimal::BigDecimal>(
        "SELECT COALESCE(SUM(quantity), 0) FROM inventory_stocks WHERE product_id = ?",
    )
    .bind(&product_id)
    .fetch_one(&pool)
    .await
    .unwrap()
    .to_i32()
    .unwrap_or(0);

    let (status, _) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/purchase-returns/{return_id}/post"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let stock_after: i32 = sqlx::query_scalar::<_, bigdecimal::BigDecimal>(
        "SELECT COALESCE(SUM(quantity), 0) FROM inventory_stocks WHERE product_id = ?",
    )
    .bind(&product_id)
    .fetch_one(&pool)
    .await
    .unwrap()
    .to_i32()
    .unwrap_or(0);
    assert_eq!(stock_after, stock_before - 2);

    // ---------- PO planning ----------
    // hubungan produk-supplier dengan parameter perencanaan
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/product-suppliers",
        Some(json!({
            "product_id": product_id,
            "supplier_id": supplier_id,
            "lead_time_days": 7,
            "min_order_quantity": 5,
            "preferred_price": "9.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let ps_id = response["data"]["id"].as_str().unwrap().to_string();

    // set parameter perencanaan langsung via SQL (kolom baru)
    sqlx::query(
        "UPDATE product_suppliers SET average_daily_sales = ?, safety_stock_quantity = ?, max_stock_quantity = ? WHERE id = ?",
    )
    .bind("2.00")
    .bind(3)
    .bind(100)
    .bind(&ps_id)
    .execute(&pool)
    .await
    .expect("set param planning");

    // stok 0 agar <= ROP
    sqlx::query("DELETE FROM inventory_stocks WHERE product_id = ?")
        .bind(&product_id)
        .execute(&pool)
        .await
        .unwrap();

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-order-plannings/calculate",
        Some(json!({ "store_id": store_id, "date": null })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(!response["data"].as_array().unwrap().is_empty());

    let (status, response) = send(
        &app,
        "GET",
        "/api/v1/purchasing/purchase-order-plannings",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let planning_id = response["data"][0]["id"].as_str().unwrap().to_string();

    // update jumlah pesanan
    let (status, _) = send(
        &app,
        "PUT",
        &format!("/api/v1/purchasing/purchase-order-plannings/{planning_id}"),
        Some(json!({ "order_qty": 12 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // abaikan satu rekomendasi
    let (status, response) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/purchase-order-plannings/{planning_id}/ignore"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["status"], "IGNORED");

    // buat rekomendasi baru lalu setujui
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-order-plannings/calculate",
        Some(json!({ "store_id": store_id, "date": null })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let new_id = response["data"][0]["id"].as_str().unwrap().to_string();

    let (status, response) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/purchase-order-plannings/{new_id}/approve"),
        Some(json!({ "order_qty": 9 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["status"], "APPROVED");
    assert!(response["data"]["purchase_order_id"].is_string());

    // ---------- Laporan ----------
    let (status, response) = send(
        &app,
        "GET",
        "/api/v1/purchasing/reports/summary?start_date=2026-12-01&end_date=2026-12-31",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(response["data"]["items"].is_array());

    let (status, response) = send(
        &app,
        "GET",
        "/api/v1/purchasing/reports/product-analysis?start_date=2026-12-01&end_date=2026-12-31",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(response["data"]["items"].is_array());

    let (status, response) = send(
        &app,
        "GET",
        "/api/v1/purchasing/reports/unfulfilled-orders?start_date=2026-01-01&end_date=2026-12-31",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(response["data"]["items"].is_array());

    reset_all(&pool).await;
}

#[tokio::test]
#[serial]
async fn purchasing_remaining_negative_http() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router(&state).with_state(state.clone()).layer(axum::middleware::from_fn(|mut req: axum::http::Request<axum::body::Body>, next: axum::middleware::Next| async move {
        req.extensions_mut().insert(shared::middleware::AuthUser { user_id: uuid::Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap(), role: "admin".to_string(), store_id: None });
        next.run(req).await
    }));

    // seed minimal
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/suppliers",
        Some(json!({ "code": "SUP-RPT-2", "name": "PT Neg" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let supplier_id = response["data"]["id"].as_str().unwrap().to_string();

    let product_id = uuid::Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO products (id, sku, name) VALUES (?, ?, ?)")
        .bind(&product_id)
        .bind("SKU-RPT-2")
        .bind("Produk Neg")
        .execute(&pool)
        .await
        .expect("seed produk");

    let warehouse_id = uuid::Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO warehouses (id, name, code) VALUES (?, ?, ?)")
        .bind(&warehouse_id)
        .bind("Gudang Neg")
        .bind("WH-RPT-2")
        .execute(&pool)
        .await
        .expect("seed gudang");

    // Direct GR: items kosong -> 422
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipts/direct",
        Some(json!({
            "supplier_id": supplier_id,
            "warehouse_id": warehouse_id,
            "reference_number": "DGR-NEG-1",
            "items": []
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    // Direct GR: supplier tidak ada -> 422
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipts/direct",
        Some(json!({
            "supplier_id": uuid::Uuid::now_v7(),
            "warehouse_id": warehouse_id,
            "reference_number": "DGR-NEG-2",
            "items": [ { "product_id": product_id, "quantity": 1, "unit_price": "1.00" } ]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Direct GR: duplikat referensi -> 409
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipts/direct",
        Some(json!({
            "supplier_id": supplier_id,
            "warehouse_id": warehouse_id,
            "reference_number": "DGR-DUP",
            "items": [ { "product_id": product_id, "quantity": 1, "unit_price": "1.00" } ]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipts/direct",
        Some(json!({
            "supplier_id": supplier_id,
            "warehouse_id": warehouse_id,
            "reference_number": "DGR-DUP",
            "items": [ { "product_id": product_id, "quantity": 1, "unit_price": "1.00" } ]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Purchase return: invoice tidak ada -> 404
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-returns",
        Some(json!({
            "purchase_invoice_id": uuid::Uuid::now_v7(),
            "warehouse_id": warehouse_id,
            "return_date": "2026-12-02",
            "items": [ { "product_id": product_id, "quantity": 1, "unit_price": "1.00" } ]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Purchase return: items kosong -> 422
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-returns",
        Some(json!({
            "purchase_invoice_id": uuid::Uuid::now_v7(),
            "warehouse_id": warehouse_id,
            "return_date": "2026-12-02",
            "items": []
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // PO planning: id tidak ada -> 404
    let (status, _) = send(
        &app,
        "GET",
        &format!(
            "/api/v1/purchasing/purchase-order-plannings/{}",
            uuid::Uuid::now_v7()
        ),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send(
        &app,
        "PUT",
        &format!(
            "/api/v1/purchasing/purchase-order-plannings/{}",
            uuid::Uuid::now_v7()
        ),
        Some(json!({ "order_qty": 3 })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Laporan: rentang tanggal tidak valid -> 422
    let (status, _) = send(
        &app,
        "GET",
        "/api/v1/purchasing/reports/summary?start_date=2026-12-31&end_date=2026-12-01",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    reset_all(&pool).await;
}

#[tokio::test]
#[serial]
async fn purchase_order_planning_menghitung_stok_per_toko() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router(&state).with_state(state.clone()).layer(axum::middleware::from_fn(|mut req: axum::http::Request<axum::body::Body>, next: axum::middleware::Next| async move {
        req.extensions_mut().insert(shared::middleware::AuthUser { user_id: uuid::Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap(), role: "admin".to_string(), store_id: None });
        next.run(req).await
    }));

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/suppliers",
        Some(json!({ "code": "SUP-RPT-ISO", "name": "PT Isolasi" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let supplier_id = response["data"]["id"].as_str().unwrap().to_string();

    let product_id = uuid::Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO products (id, sku, name) VALUES (?, ?, ?)")
        .bind(&product_id)
        .bind("SKU-RPT-ISO")
        .bind("Produk Isolasi")
        .execute(&pool)
        .await
        .expect("seed produk");

    let ps_id = uuid::Uuid::now_v7().to_string();
    sqlx::query(
        "INSERT INTO product_suppliers (id, product_id, supplier_id, lead_time_days, \
         average_daily_sales, safety_stock_quantity, max_stock_quantity) \
         VALUES (?, ?, ?, 7, 1.000, 0.000, 100.000)",
    )
    .bind(&ps_id)
    .bind(&product_id)
    .bind(&supplier_id)
    .execute(&pool)
    .await
    .expect("seed product_supplier");

    let store_a = uuid::Uuid::now_v7().to_string();
    let store_b = uuid::Uuid::now_v7().to_string();
    for (id, code, name) in [
        (&store_a, "STR-RPT-A", "Toko A"),
        (&store_b, "STR-RPT-B", "Toko B"),
    ] {
        sqlx::query("INSERT INTO stores (id, name, code) VALUES (?, ?, ?)")
            .bind(id)
            .bind(name)
            .bind(code)
            .execute(&pool)
            .await
            .expect("seed toko");
    }
    for (store, code, stock) in [
        (&store_a, "WH-RPT-A", "3.000"),
        (&store_b, "WH-RPT-B", "10.000"),
    ] {
        let warehouse_id = uuid::Uuid::now_v7().to_string();
        sqlx::query("INSERT INTO warehouses (id, store_id, name, code) VALUES (?, ?, ?, ?)")
            .bind(&warehouse_id)
            .bind(store)
            .bind(code)
            .bind(code)
            .execute(&pool)
            .await
            .expect("seed gudang");
        sqlx::query(
            "INSERT INTO inventory_stocks (id, warehouse_id, product_id, quantity) VALUES (?, ?, ?, ?)",
        )
        .bind(uuid::Uuid::now_v7().to_string())
        .bind(&warehouse_id)
        .bind(&product_id)
        .bind(stock)
        .execute(&pool)
        .await
        .expect("seed stok");
    }

    for (store, expected) in [(&store_a, "3.000"), (&store_b, "10.000")] {
        let (status, response) = send(
            &app,
            "POST",
            "/api/v1/purchasing/purchase-order-plannings/calculate",
            Some(json!({ "store_id": store, "date": null })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{response}");
        let planning = response["data"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["product_id"] == product_id.as_str())
            .expect("rencana untuk produk uji");
        assert_eq!(planning["store_id"], store.as_str());
        assert_eq!(
            planning["current_stock"], expected,
            "stok hanya dari toko ini"
        );
    }

    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-order-plannings/calculate",
        Some(json!({ "store_id": uuid::Uuid::now_v7(), "date": null })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    reset_all(&pool).await;
    sqlx::query("DELETE FROM stores WHERE code LIKE 'STR-RPT%'")
        .execute(&pool)
        .await
        .expect("bersihkan toko");
}
