//! Test posting penerimaan: status berubah, stok bertambah, jurnal dibuat,
//! dan semua tulisan batal bila satu langkah gagal.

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
        "DELETE FROM journal_entry_lines WHERE journal_entry_id IN \
         (SELECT id FROM journal_entries WHERE reference_number LIKE 'GR-%')",
        "DELETE FROM journal_entries WHERE reference_number LIKE 'GR-%'",
        "DELETE FROM goods_receipt_items WHERE goods_receipt_id IN \
         (SELECT id FROM goods_receipts WHERE reference_number LIKE 'GR-%')",
        "DELETE FROM goods_receipts WHERE reference_number LIKE 'GR-%'",
        "DELETE FROM purchase_order_items WHERE purchase_order_id IN \
         (SELECT id FROM purchase_orders WHERE reference_number LIKE 'PO-GRP%')",
        "DELETE FROM purchase_orders WHERE reference_number LIKE 'PO-GRP%'",
        "DELETE FROM suppliers WHERE code LIKE 'SUP-GRP%'",
        "DELETE FROM inventory_stocks WHERE product_id IN (SELECT id FROM products WHERE sku LIKE 'SKU-GRP%')",
        "DELETE FROM warehouses WHERE code LIKE 'WH-GRP%'",
        "DELETE FROM products WHERE sku LIKE 'SKU-GRP%'",
    ] {
        sqlx::query(statement)
            .execute(&mut *conn)
            .await
            .expect("reset tabel posting penerimaan");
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
    q.to_i32().unwrap_or(0)
}

#[tokio::test]
#[serial]
async fn posting_penerimaan_http() {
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
        Some(json!({ "code": "SUP-GRP-1", "name": "PT Sumber" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let supplier_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let product_id = uuid::Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO products (id, sku, name, stock_quantity) VALUES (?, ?, ?, ?)")
        .bind(&product_id)
        .bind("SKU-GRP-1")
        .bind("Produk Uji")
        .bind(2)
        .execute(&pool)
        .await
        .expect("seed produk harus sukses");

    let warehouse_id = uuid::Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO warehouses (id, name, code) VALUES (?, ?, ?)")
        .bind(&warehouse_id)
        .bind("Gudang Uji")
        .bind("WH-GRP-1")
        .execute(&pool)
        .await
        .expect("seed gudang harus sukses");

    sqlx::query("INSERT INTO inventory_stocks (id, warehouse_id, product_id, quantity, average_buy_price) VALUES (?, ?, ?, ?, ?)")
        .bind(uuid::Uuid::now_v7().to_string())
        .bind(&warehouse_id)
        .bind(&product_id)
        .bind("2")
        .bind("0")
        .execute(&pool)
        .await
        .expect("seed stok awal harus sukses");

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-orders",
        Some(json!({
            "supplier_id": supplier_id,
            "reference_number": "PO-GRP-1",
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

    let create_receipt = |reference: &'static str| {
        let app = app.clone();
        let order_id = order_id.clone();
        let warehouse_id = warehouse_id.clone();
        async move {
            let (status, response) = send(
                &app,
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
    };

    let receipt_id = create_receipt("GR-1").await;
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipt-items",
        Some(json!({
            "goods_receipt_id": receipt_id,
            "product_id": product_id,
            "quantity": 3,
            "unit_price": "10.50",
            "total_price": "31.50"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    // stok belum berubah sebelum posting
    assert_eq!(stock(&pool, &product_id).await, 2);

    // posting: status berubah, stok bertambah, jurnal dibuat
    let (status, response) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/goods-receipts/{receipt_id}/post"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["status"], "received");
    assert!(response["data"]["received_at"].is_string());

    assert_eq!(stock(&pool, &product_id).await, 5);

    let entry = sqlx::query_as::<_, (String, String, bool, Option<time::PrimitiveDateTime>)>(
        "SELECT id, reference_number, posted, posted_at FROM journal_entries \
         WHERE reference_number = 'GR-1'",
    )
    .fetch_one(&pool)
    .await
    .expect("jurnal harus ada");
    assert!(entry.2);
    assert!(entry.3.is_some());

    let lines = sqlx::query_as::<_, (String, bigdecimal::BigDecimal, bigdecimal::BigDecimal)>(
        "SELECT account.code, line.debit, line.credit FROM journal_entry_lines line \
         JOIN chart_of_accounts account ON account.id = line.account_id \
         WHERE line.journal_entry_id = ? ORDER BY line.line_order ASC",
    )
    .bind(&entry.0)
    .fetch_all(&pool)
    .await
    .expect("baris jurnal terbaca");
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].0, "1-1300");
    assert_eq!(lines[0].1.to_string(), "31.50");
    assert_eq!(lines[0].2, bigdecimal::BigDecimal::from(0));
    assert_eq!(lines[1].0, "2-1000");
    assert_eq!(lines[1].1, bigdecimal::BigDecimal::from(0));
    assert_eq!(lines[1].2.to_string(), "31.50");

    // posting kedua harus 409 dan tidak menambah stok lagi
    let (status, response) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/goods-receipts/{receipt_id}/post"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(response["errors"][0]["code"], "ERR_CONFLICT");
    assert_eq!(stock(&pool, &product_id).await, 5);

    // penerimaan tanpa baris harus 422
    let empty_id = create_receipt("GR-2").await;
    let (status, response) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/goods-receipts/{empty_id}/post"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    // id tidak ada harus 404
    let (status, _) = send(
        &app,
        "POST",
        &format!(
            "/api/v1/purchasing/goods-receipts/{}/post",
            uuid::Uuid::now_v7()
        ),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // gagal jurnal (referensi bentrok) membatalkan ubahan stok dan status
    let receipt_id = create_receipt("GR-3").await;
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipt-items",
        Some(json!({
            "goods_receipt_id": receipt_id,
            "product_id": product_id,
            "quantity": 4,
            "unit_price": "5.00",
            "total_price": "20.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    sqlx::query("INSERT INTO journal_entries (id, reference_number, entry_date) VALUES (?, ?, ?)")
        .bind(uuid::Uuid::now_v7().to_string())
        .bind("GR-3")
        .bind(time::Date::from_calendar_date(2026, time::Month::January, 5).expect("tanggal valid"))
        .execute(&pool)
        .await
        .expect("seed jurnal bentrok harus sukses");

    let (status, _) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/goods-receipts/{receipt_id}/post"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let saved = sqlx::query_as::<_, (String, Option<time::PrimitiveDateTime>)>(
        "SELECT status, received_at FROM goods_receipts WHERE id = ?",
    )
    .bind(&receipt_id)
    .fetch_one(&pool)
    .await
    .expect("penerimaan terbaca");
    assert_eq!(saved.0, "pending");
    assert!(saved.1.is_none());
    assert_eq!(stock(&pool, &product_id).await, 5);

    reset_all(&pool).await;
}
