//! Test alur penerimaan parsial: terima sebagian, cek status pesanan dan
//! sisa kuantitas, lalu terima sisanya sampai pesanan selesai.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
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
        "DELETE FROM journal_entry_lines WHERE journal_entry_id IN \
         (SELECT id FROM journal_entries WHERE reference_number LIKE 'GR-PRP%')",
        "DELETE FROM journal_entries WHERE reference_number LIKE 'GR-PRP%'",
        "DELETE FROM goods_receipt_items WHERE goods_receipt_id IN \
         (SELECT id FROM goods_receipts WHERE reference_number LIKE 'GR-PRP%')",
        "DELETE FROM goods_receipts WHERE reference_number LIKE 'GR-PRP%'",
        "DELETE FROM purchase_order_items WHERE purchase_order_id IN \
         (SELECT id FROM purchase_orders WHERE reference_number LIKE 'PO-PRP%')",
        "DELETE FROM purchase_orders WHERE reference_number LIKE 'PO-PRP%'",
        "DELETE FROM suppliers WHERE code LIKE 'SUP-PRP%'",
        "DELETE FROM warehouses WHERE code LIKE 'WH-PRP%'",
        "DELETE FROM products WHERE sku LIKE 'SKU-PRP%'",
    ] {
        sqlx::query(statement)
            .execute(&mut *conn)
            .await
            .expect("reset tabel penerimaan parsial");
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

async fn stock(pool: &MySqlPool, product_id: &str) -> i32 {
    let q: bigdecimal::BigDecimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(quantity), 0) FROM inventory_stocks WHERE product_id = ?",
    )
    .bind(product_id)
    .fetch_one(pool)
    .await
    .expect("stok terbaca");
    use bigdecimal::ToPrimitive;
    q.to_i32().unwrap_or(0)
}

/// Baris pesanan pembelian beserta jumlah diterima dan sisanya.
async fn order_items(app: &Router, order_id: &str) -> Value {
    let (status, response) = send(
        app,
        "GET",
        &format!("/api/v1/purchasing/purchase-order-items?purchase_order_id={order_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    response["data"].clone()
}

async fn order_status(app: &Router, order_id: &str) -> String {
    let (status, response) = send(
        app,
        "GET",
        &format!("/api/v1/purchasing/purchase-orders/{order_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    response["data"]["status"]
        .as_str()
        .expect("status ada")
        .to_string()
}

async fn create_receipt(
    app: &Router,
    reference: &str,
    order_id: &str,
    warehouse_id: &str,
) -> String {
    let (status, response) = send(
        app,
        "POST",
        "/api/v1/purchasing/goods-receipts",
        Some(json!({
            "purchase_order_id": order_id,
            "reference_number": reference,
            "warehouse_id": warehouse_id
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    response["data"]["id"].as_str().expect("id ada").to_string()
}

async fn receive(
    app: &Router,
    receipt_id: &str,
    order_item_id: &str,
    product_id: &str,
    quantity: i32,
    rejected_quantity: i32,
) -> (StatusCode, Value) {
    let mut body = json!({
        "goods_receipt_id": receipt_id,
        "purchase_order_item_id": order_item_id,
        "product_id": product_id,
        "quantity": quantity,
        "unit_price": "10.00",
        "total_price": format!("{}.00", quantity * 10)
    });
    if rejected_quantity > 0 {
        body["rejected_quantity"] = json!(rejected_quantity);
        body["reject_reason"] = json!("kemasan rusak");
    }

    send(
        app,
        "POST",
        "/api/v1/purchasing/goods-receipt-items",
        Some(body),
    )
    .await
}

async fn post_receipt(app: &Router, receipt_id: &str) -> Value {
    let (status, response) = send(
        app,
        "POST",
        &format!("/api/v1/purchasing/goods-receipts/{receipt_id}/post"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    response["data"].clone()
}

#[tokio::test]
#[serial]
async fn penerimaan_parsial_lalu_sisa_http() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    // Akun jurnal dari 0004_seed_core.sql; test lain bisa menghapusnya, jadi pastikan ada.
    for (code, name, account_type) in [
        ("1-1300", "Persediaan", "Asset"),
        ("2-1000", "Utang Usaha", "Liability"),
    ] {
        sqlx::query(
            "INSERT INTO chart_of_accounts (id, code, name, type) VALUES (?, ?, ?, ?) \
             ON DUPLICATE KEY UPDATE name = VALUES(name)",
        )
        .bind(uuid::Uuid::now_v7().to_string())
        .bind(code)
        .bind(name)
        .bind(account_type)
        .execute(&pool)
        .await
        .expect("seed akun jurnal harus sukses");
    }

    let state = AppState::new(pool.clone(), config());
    let app = router(&state).with_state(state.clone()).layer(axum::middleware::from_fn(|mut req: axum::http::Request<axum::body::Body>, next: axum::middleware::Next| async move {
        req.extensions_mut().insert(shared::middleware::AuthUser { user_id: uuid::Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap(), role: "admin".to_string() });
        next.run(req).await
    }));

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/suppliers",
        Some(json!({ "code": "SUP-PRP-1", "name": "PT Parsial" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let supplier_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let product_id = uuid::Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO products (id, sku, name, stock_quantity) VALUES (?, ?, ?, ?)")
        .bind(&product_id)
        .bind("SKU-PRP-1")
        .bind("Produk Parsial")
        .bind(0)
        .execute(&pool)
        .await
        .expect("seed produk harus sukses");

    let warehouse_id = uuid::Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO warehouses (id, name, code) VALUES (?, ?, ?)")
        .bind(&warehouse_id)
        .bind("Gudang Parsial")
        .bind("WH-PRP-1")
        .execute(&pool)
        .await
        .expect("seed gudang harus sukses");

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-orders",
        Some(json!({
            "supplier_id": supplier_id,
            "reference_number": "PO-PRP-1",
            "total_amount": "100.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let order_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, _) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/purchase-orders/{order_id}/approve"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-order-items",
        Some(json!({
            "purchase_order_id": order_id,
            "product_id": product_id,
            "quantity": 10,
            "unit_price": "10.00",
            "total_price": "100.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let order_item_id = response["data"]["id"].as_str().expect("id ada").to_string();
    assert_eq!(response["data"]["received_quantity"], "0");
    assert_eq!(response["data"]["remaining_quantity"], "10.000");

    // Penerimaan pertama: 4 dari 10.
    let first_receipt = create_receipt(&app, "GR-PRP-1", &order_id, &warehouse_id).await;
    let (status, _) = receive(&app, &first_receipt, &order_item_id, &product_id, 4, 0).await;
    assert_eq!(status, StatusCode::CREATED);

    // Penerimaan melebihi pesanan ditolak, termasuk baris yang belum diposting.
    let (status, response) = receive(&app, &first_receipt, &order_item_id, &product_id, 7, 0).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    // Sebelum posting belum ada yang diterima.
    let items = order_items(&app, &order_id).await;
    assert_eq!(items[0]["received_quantity"], "0");
    assert_eq!(items[0]["remaining_quantity"], "10.000");

    let posted = post_receipt(&app, &first_receipt).await;
    assert_eq!(posted["status"], "received");

    // Pesanan jadi partially_received, sisa 6.
    assert_eq!(order_status(&app, &order_id).await, "partially_received");
    let items = order_items(&app, &order_id).await;
    assert_eq!(items[0]["received_quantity"], "4.000");
    assert_eq!(items[0]["remaining_quantity"], "6.000");
    assert_eq!(stock(&pool, &product_id).await, 4);

    // Penerimaan kedua: 6 unit datang, 1 rusak. Barang ditolak tidak
    // menambah jumlah diterima, jadi pesanan belum penuh.
    let second_receipt = create_receipt(&app, "GR-PRP-2", &order_id, &warehouse_id).await;
    let (status, response) =
        receive(&app, &second_receipt, &order_item_id, &product_id, 6, 1).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(response["data"]["rejected_quantity"], "1.000");
    assert_eq!(response["data"]["received_quantity"], "5.000");

    // Sebelum posting, jumlah diterima belum berubah.
    let items = order_items(&app, &order_id).await;
    assert_eq!(items[0]["received_quantity"], "4.000");
    assert_eq!(items[0]["remaining_quantity"], "6.000");

    post_receipt(&app, &second_receipt).await;

    // Yang ditolak tidak dihitung: 4 + 5 = 9, sisa 1.
    assert_eq!(order_status(&app, &order_id).await, "partially_received");
    let items = order_items(&app, &order_id).await;
    assert_eq!(items[0]["received_quantity"], "9.000");
    assert_eq!(items[0]["remaining_quantity"], "1.000");
    assert_eq!(stock(&pool, &product_id).await, 9);

    // Penerimaan ketiga: sisa 1 unit, pesanan penuh.
    let third_receipt = create_receipt(&app, "GR-PRP-3", &order_id, &warehouse_id).await;
    let (status, _) = receive(&app, &third_receipt, &order_item_id, &product_id, 1, 0).await;
    assert_eq!(status, StatusCode::CREATED);

    post_receipt(&app, &third_receipt).await;

    assert_eq!(order_status(&app, &order_id).await, "received");
    let items = order_items(&app, &order_id).await;
    assert_eq!(items[0]["received_quantity"], "10.000");
    assert_eq!(items[0]["remaining_quantity"], "0");
    assert_eq!(stock(&pool, &product_id).await, 10);

    // Penerimaan keempat ditolak karena pesanan sudah diterima penuh.
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipts",
        Some(json!({
            "purchase_order_id": order_id,
            "reference_number": "GR-PRP-4",
            "warehouse_id": warehouse_id
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    reset_all(&pool).await;
}
