use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use bigdecimal::BigDecimal;
use sales::presentation::routes::router;
use serde_json::{Value, json};
use serial_test::serial;
use shared::{config::Config, state::AppState};
use sqlx::MySqlPool;
use std::str::FromStr;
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
        .expect("matikan fk");
    for statement in [
        "DELETE FROM sales_item_promotions",
        "DELETE FROM promotion_usage_logs",
        "DELETE FROM promotion_rewards",
        "DELETE FROM promotion_conditions",
        "DELETE FROM promotion_target_items",
        "DELETE FROM promotions_products",
        "DELETE FROM promotions",
        "DELETE FROM pos_invoices",
        "DELETE FROM pos_sessions",
        "DELETE FROM pos_registers",
        "DELETE FROM products WHERE sku LIKE 'SKU-UJI-%'",
        "DELETE FROM customers WHERE code LIKE 'CUST-UJI%'",
        "DELETE FROM users WHERE email LIKE 'uji-%'",
        "DELETE FROM journal_entry_lines WHERE journal_entry_id IN \
         (SELECT id FROM journal_entries WHERE reference_number LIKE 'POS-%' \
          OR reference_number LIKE 'VOID-POS-%')",
        "DELETE FROM journal_entries WHERE reference_number LIKE 'POS-%' \
         OR reference_number LIKE 'VOID-POS-%'",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(statement))
            .execute(&mut *conn)
            .await
            .expect("reset tabel");
    }
    sqlx::query("SET FOREIGN_KEY_CHECKS = 1")
        .execute(&mut *conn)
        .await
        .expect("nyalakan fk");
}

/// Akun jurnal penjualan; test finance lain boleh menghapus seed, jadi diisi
/// ulang dengan `INSERT IGNORE`.
async fn seed_accounts(pool: &MySqlPool) {
    for (id, code, name) in [
        ("00000000-0000-4000-8000-0000000007a1", "1-1000", "Kas"),
        ("00000000-0000-4000-8000-0000000007a2", "1-1100", "Bank"),
        (
            "00000000-0000-4000-8000-0000000007a3",
            "4-1000",
            "Pendapatan Penjualan",
        ),
    ] {
        let account_type = if code.starts_with('4') {
            "Revenue"
        } else {
            "Asset"
        };
        sqlx::query(
            "INSERT IGNORE INTO chart_of_accounts (id, code, name, type) VALUES (?, ?, ?, ?)",
        )
        .bind(id)
        .bind(code)
        .bind(name)
        .bind(account_type)
        .execute(pool)
        .await
        .expect("seed akun");
    }
}

async fn seed_session(pool: &MySqlPool, status: &str) -> (Uuid, Uuid) {
    let warehouse_id = Uuid::now_v7();
    sqlx::query("INSERT INTO warehouses (id, name, code) VALUES (?, 'Gudang Uji', ?)")
        .bind(warehouse_id.to_string())
        .bind(format!("WH-UJI-{}", warehouse_id))
        .execute(pool)
        .await
        .expect("seed gudang");

    let register_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO pos_registers (id, name, code, status, starting_cash, warehouse_id) \
         VALUES (?, 'Kasir Uji', 'POS-UJI', 'active', 0, ?)",
    )
    .bind(register_id.to_string())
    .bind(warehouse_id.to_string())
    .execute(pool)
    .await
    .expect("seed register");

    let user_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO users (id, email, password_hash, full_name, is_active, role) \
         VALUES (?, ?, 'hash-uji', 'Kasir Uji', TRUE, 'admin')",
    )
    .bind(user_id.to_string())
    .bind(format!("uji-{user_id}@contoh.id"))
    .execute(pool)
    .await
    .expect("seed user");

    let session_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO pos_sessions (id, pos_register_id, warehouse_id, user_id, start_cash, expected_cash, \
         status) VALUES (?, ?, ?, ?, 0, 0, ?)",
    )
    .bind(session_id.to_string())
    .bind(register_id.to_string())
    .bind(warehouse_id.to_string())
    .bind(user_id.to_string())
    .bind(status)
    .execute(pool)
    .await
    .expect("seed sesi");

    (session_id, user_id)
}

async fn seed_product(pool: &MySqlPool, sku: &str, price: &str, stock: i32) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO products (id, sku, name, price, is_active) \
         VALUES (?, ?, 'Produk Uji', ?, TRUE)",
    )
    .bind(id.to_string())
    .bind(sku)
    .bind(BigDecimal::from_str(price).expect("harga valid"))
    .execute(pool)
    .await
    .expect("seed produk");

    // Seed stok di gudang terbaru (dari seed_session) agar POS bisa mengurangi.
    if let Ok(wh) = sqlx::query_scalar::<_, String>(
        "SELECT id FROM warehouses ORDER BY created_at DESC LIMIT 1",
    )
    .fetch_one(pool)
    .await
    {
        let _ = sqlx::query(
            "INSERT INTO inventory_stocks (id, warehouse_id, product_id, quantity, average_buy_price) \
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(Uuid::now_v7().to_string())
        .bind(wh)
        .bind(id.to_string())
        .bind(stock)
        .bind("0")
        .execute(pool)
        .await;
    }

    id
}

async fn stock_of(pool: &MySqlPool, product_id: Uuid) -> i32 {
    let q: bigdecimal::BigDecimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(quantity), 0) FROM inventory_stocks WHERE product_id = ?",
    )
    .bind(product_id.to_string())
    .fetch_one(pool)
    .await
    .expect("baca stok");
    use bigdecimal::ToPrimitive;
    q.to_i32().unwrap_or(0)
}

async fn send(
    app: &axum::Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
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
async fn create_invoice_mengurangi_stok_dan_membuat_jurnal() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id) = seed_session(&pool, "open").await;
    let product_id = seed_product(&pool, "SKU-UJI-1", "10000.00", 10).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "server_user_id": user_id,
            "payment_method": "CASH",
            "discount_amount": "2000.00",
            "tax_amount": "0",
            "items": [{ "product_id": product_id, "quantity": 2 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(response["data"]["subtotal"], "20000.00");
    assert_eq!(response["data"]["discount_amount"], "2000.00");
    assert_eq!(response["data"]["total_amount"], "18000.00");
    assert_eq!(response["data"]["status"], "PAID");
    assert_eq!(response["data"]["items"][0]["quantity"], "2.000");
    assert_eq!(response["data"]["items"][0]["unit_price"], "10000.00");
    assert_eq!(response["data"]["items"][0]["total_price"], "20000.00");
    let invoice_id = response["data"]["id"].as_str().expect("id ada").to_string();

    assert_eq!(
        stock_of(&pool, product_id).await,
        8,
        "stok berkurang sekali"
    );

    let reference = format!("POS-{invoice_id}");
    let debit: Option<BigDecimal> = sqlx::query_scalar(
        "SELECT SUM(jel.debit) FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.journal_entry_id \
         WHERE je.reference_number = ?",
    )
    .bind(&reference)
    .fetch_one(&pool)
    .await
    .expect("baca jurnal");
    assert_eq!(
        debit,
        Some(BigDecimal::from_str("18000.00").expect("valid"))
    );
    let lines: i64 = sqlx::query_scalar(
        "SELECT CAST(COUNT(*) AS SIGNED) FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.journal_entry_id \
         WHERE je.reference_number = ?",
    )
    .bind(&reference)
    .fetch_one(&pool)
    .await
    .expect("hitung baris jurnal");
    assert_eq!(lines, 2);

    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/sales/pos-invoices/{invoice_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        response["data"]["items"].as_array().expect("array").len(),
        1
    );

    let (status, response) = send(&app, "GET", "/api/v1/sales/pos-invoices", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"].as_array().expect("array").len(), 1);
}

#[tokio::test]
#[serial]
async fn invoice_tunai_menambah_expected_cash_sesi() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id) = seed_session(&pool, "open").await;
    sqlx::query(
        "UPDATE pos_sessions SET start_cash = 100000.00, expected_cash = 100000.00 WHERE id = ?",
    )
    .bind(session_id.to_string())
    .execute(&pool)
    .await
    .expect("isi kas awal");
    let product_id = seed_product(&pool, "SKU-UJI-1", "10000.00", 10).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    // Invoice tunai menambah kas yang diharapkan.
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "server_user_id": user_id,
            "payment_method": "CASH",
            "discount_amount": "2000.00",
            "items": [{ "product_id": product_id, "quantity": 2 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(response["data"]["total_amount"], "18000.00");

    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/sales/pos-sessions/{session_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["expected_cash"], "118000.00");

    // Invoice non-tunai tidak menambah kas laci.
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "server_user_id": user_id,
            "payment_method": "TRANSFER",
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");

    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/sales/pos-sessions/{session_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["expected_cash"], "118000.00");

    // Tutup dengan kas aktual sama dengan kas yang diharapkan: selisih nol.
    let (status, response) = send(
        &app,
        "POST",
        &format!("/api/v1/sales/pos-sessions/{session_id}/close"),
        Some(json!({ "actual_cash": "118000.00" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["end_cash"], "118000.00");
    // Selisih nol ditulis tanpa desimal oleh BigDecimal.
    assert_eq!(response["data"]["cash_difference"], "0");
}

#[tokio::test]
#[serial]
async fn create_invoice_menolak_stok_kurang_dan_sesi_tutup() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let (session_id, user_id) = seed_session(&pool, "open").await;
    let product_id = seed_product(&pool, "SKU-UJI-1", "10000.00", 10).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let body = json!({
        "pos_session_id": session_id,
        "server_user_id": user_id,
        "payment_method": "CASH",
        "items": [{ "product_id": product_id, "quantity": 11 }]
    });
    let (status, response) = send(&app, "POST", "/api/v1/sales/pos-invoices", Some(body)).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(response["errors"][0]["code"], "ERR_CONFLICT");
    assert_eq!(stock_of(&pool, product_id).await, 10, "stok tidak berubah");

    let invoices: i64 = sqlx::query_scalar("SELECT CAST(COUNT(*) AS SIGNED) FROM pos_invoices")
        .fetch_one(&pool)
        .await
        .expect("hitung invoice");
    assert_eq!(invoices, 0, "invoice tidak tersimpan");

    let journal: i64 = sqlx::query_scalar(
        "SELECT CAST(COUNT(*) AS SIGNED) FROM journal_entries WHERE reference_number LIKE 'POS-%'",
    )
    .fetch_one(&pool)
    .await
    .expect("hitung jurnal");
    assert_eq!(journal, 0, "jurnal tidak tersimpan");

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "items": [{ "product_id": Uuid::now_v7(), "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "discount_amount": "50000.00",
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    sqlx::query("UPDATE pos_sessions SET status = 'closed' WHERE id = ?")
        .bind(session_id.to_string())
        .execute(&pool)
        .await
        .expect("tutup sesi");

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(response["errors"][0]["code"], "ERR_CONFLICT");
    assert_eq!(stock_of(&pool, product_id).await, 10, "stok tetap utuh");
}

#[tokio::test]
#[serial]
async fn invoice_menerapkan_promo_dan_mencatat_riwayat() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id) = seed_session(&pool, "open").await;
    let product_id = seed_product(&pool, "SKU-UJI-PROMO", "10000.00", 10).await;

    // Bersihkan promo lama agar hanya promo uji yang aktif.
    let mut conn = pool.acquire().await.expect("conn");
    for statement in [
        "DELETE FROM sales_item_promotions",
        "DELETE FROM promotion_usage_logs",
        "DELETE FROM promotion_rewards",
        "DELETE FROM promotion_conditions",
        "DELETE FROM promotion_target_items",
        "DELETE FROM promotions_products",
        "DELETE FROM promotions",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(statement))
            .execute(&mut *conn)
            .await
            .expect("reset promo");
    }

    let promotion_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotions (id, code, name, type, value, start_date, end_date, is_active) \
         VALUES (?, 'PROMO-UJI', 'Promo Uji', 'percentage', 0, '2026-01-01 00:00:00', '2026-12-31 23:59:59', TRUE)",
    )
    .bind(promotion_id.to_string())
    .execute(&pool)
    .await
    .expect("seed promo");

    let reward_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotion_rewards (id, promotion_id, reward_type, target_type, target_id, reward_value) \
         VALUES (?, ?, 'discount_pct', 'cart_total', NULL, 10.00)",
    )
    .bind(reward_id.to_string())
    .bind(promotion_id.to_string())
    .execute(&pool)
    .await
    .expect("seed reward");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "server_user_id": user_id,
            "payment_method": "CASH",
            "items": [{ "product_id": product_id, "quantity": 2 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(response["data"]["subtotal"], "20000.00");
    assert_eq!(response["data"]["discount_amount"], "2000.00");
    assert_eq!(response["data"]["total_amount"], "18000.00");

    let invoice_id = response["data"]["id"].as_str().expect("id ada").to_string();
    let count: i64 = sqlx::query_scalar(
        "SELECT CAST(COUNT(*) AS SIGNED) FROM sales_item_promotions WHERE promotion_id = ?",
    )
    .bind(promotion_id.to_string())
    .fetch_one(&pool)
    .await
    .expect("hitung riwayat");
    assert_eq!(count, 1);

    let times_used: i32 = sqlx::query_scalar("SELECT times_used FROM promotions WHERE id = ?")
        .bind(promotion_id.to_string())
        .fetch_one(&pool)
        .await
        .expect("baca times_used");
    assert_eq!(times_used, 1);

    let usage_count: i64 = sqlx::query_scalar(
        "SELECT CAST(COUNT(*) AS SIGNED) FROM promotion_usage_logs WHERE promotion_id = ?",
    )
    .bind(promotion_id.to_string())
    .fetch_one(&pool)
    .await
    .expect("hitung usage");
    assert_eq!(usage_count, 1);

    let _ = invoice_id;
}

#[tokio::test]
#[serial]
async fn invoice_menolak_promo_kuota_habis() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id) = seed_session(&pool, "open").await;
    let product_id = seed_product(&pool, "SKU-UJI-KUOTA", "10000.00", 10).await;

    let promotion_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotions (id, code, name, type, value, start_date, end_date, is_active, usage_limit, times_used) \
         VALUES (?, 'PROMO-KUOTA', 'Promo Kuota', 'percentage', 0, '2026-01-01 00:00:00', '2026-12-31 23:59:59', TRUE, 1, 0)",
    )
    .bind(promotion_id.to_string())
    .execute(&pool)
    .await
    .expect("seed promo");

    let reward_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotion_rewards (id, promotion_id, reward_type, target_type, target_id, reward_value) \
         VALUES (?, ?, 'discount_pct', 'cart_total', NULL, 10.00)",
    )
    .bind(reward_id.to_string())
    .bind(promotion_id.to_string())
    .execute(&pool)
    .await
    .expect("seed reward");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "server_user_id": user_id,
            "payment_method": "CASH",
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let times_used: i32 = sqlx::query_scalar("SELECT times_used FROM promotions WHERE id = ?")
        .bind(promotion_id.to_string())
        .fetch_one(&pool)
        .await
        .expect("baca times_used");
    assert_eq!(times_used, 1);

    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "server_user_id": user_id,
            "payment_method": "CASH",
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_ne!(status, StatusCode::CREATED);

    let times_used: i32 = sqlx::query_scalar("SELECT times_used FROM promotions WHERE id = ?")
        .bind(promotion_id.to_string())
        .fetch_one(&pool)
        .await
        .expect("baca times_used");
    assert_eq!(times_used, 1);
}

#[tokio::test]
#[serial]
async fn invoice_konkuren_promo_kuota_satu() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id) = seed_session(&pool, "open").await;
    let product_id = seed_product(&pool, "SKU-UJI-KONKUREN", "10000.00", 10).await;

    let promotion_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotions (id, code, name, type, value, start_date, end_date, is_active, usage_limit, times_used) \
         VALUES (?, 'PROMO-KONKUREN', 'Promo Konkuren', 'percentage', 0, '2026-01-01 00:00:00', '2026-12-31 23:59:59', TRUE, 1, 0)",
    )
    .bind(promotion_id.to_string())
    .execute(&pool)
    .await
    .expect("seed promo");

    let reward_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotion_rewards (id, promotion_id, reward_type, target_type, target_id, reward_value) \
         VALUES (?, ?, 'discount_pct', 'cart_total', NULL, 10.00)",
    )
    .bind(reward_id.to_string())
    .bind(promotion_id.to_string())
    .execute(&pool)
    .await
    .expect("seed reward");

    let app1 = router().with_state(AppState::new(pool.clone(), config()));
    let app2 = router().with_state(AppState::new(pool.clone(), config()));

    let body = json!({
        "pos_session_id": session_id,
        "server_user_id": user_id,
        "payment_method": "CASH",
        "items": [{ "product_id": product_id, "quantity": 1 }]
    });

    let (r1, r2) = tokio::join!(
        send(
            &app1,
            "POST",
            "/api/v1/sales/pos-invoices",
            Some(body.clone())
        ),
        send(&app2, "POST", "/api/v1/sales/pos-invoices", Some(body)),
    );

    let successes = [r1.0, r2.0]
        .iter()
        .filter(|s| **s == StatusCode::CREATED)
        .count();
    assert_eq!(successes, 1);

    let times_used: i32 = sqlx::query_scalar("SELECT times_used FROM promotions WHERE id = ?")
        .bind(promotion_id.to_string())
        .fetch_one(&pool)
        .await
        .expect("baca times_used");
    assert_eq!(times_used, 1);

    let invoice_count: i64 =
        sqlx::query_scalar("SELECT CAST(COUNT(*) AS SIGNED) FROM pos_invoices")
            .fetch_one(&pool)
            .await
            .expect("hitung invoice");
    assert_eq!(invoice_count, 1);
}

#[tokio::test]
#[serial]
async fn invoice_membatasi_promo_per_pelanggan() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id) = seed_session(&pool, "open").await;
    let product_id = seed_product(&pool, "SKU-UJI-CUST", "10000.00", 10).await;

    let customer_id = Uuid::now_v7();
    sqlx::query("INSERT INTO customers (id, code, name) VALUES (?, 'CUST-UJI', 'Pelanggan Uji')")
        .bind(customer_id.to_string())
        .execute(&pool)
        .await
        .expect("seed customer");

    let promotion_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotions (id, code, name, type, value, start_date, end_date, is_active, limit_per_customer) \
         VALUES (?, 'PROMO-CUST', 'Promo Pelanggan', 'percentage', 0, '2026-01-01 00:00:00', '2026-12-31 23:59:59', TRUE, 1)",
    )
    .bind(promotion_id.to_string())
    .execute(&pool)
    .await
    .expect("seed promo");

    let reward_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotion_rewards (id, promotion_id, reward_type, target_type, target_id, reward_value) \
         VALUES (?, ?, 'discount_pct', 'cart_total', NULL, 10.00)",
    )
    .bind(reward_id.to_string())
    .bind(promotion_id.to_string())
    .execute(&pool)
    .await
    .expect("seed reward");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "server_user_id": user_id,
            "customer_id": customer_id,
            "payment_method": "CASH",
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "server_user_id": user_id,
            "customer_id": customer_id,
            "payment_method": "CASH",
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(response["data"]["discount_amount"], "0");

    let times_used: i32 = sqlx::query_scalar("SELECT times_used FROM promotions WHERE id = ?")
        .bind(promotion_id.to_string())
        .fetch_one(&pool)
        .await
        .expect("baca times_used");
    assert_eq!(times_used, 1);

    let usage_count: i64 = sqlx::query_scalar(
        "SELECT CAST(COUNT(*) AS SIGNED) FROM promotion_usage_logs WHERE promotion_id = ? AND customer_id = ?",
    )
    .bind(promotion_id.to_string())
    .bind(customer_id.to_string())
    .fetch_one(&pool)
    .await
    .expect("hitung usage");
    assert_eq!(usage_count, 1);
}

#[tokio::test]
#[serial]
async fn invoice_reset_limit_harian_memperbolehkan_pemakaian_setelah_kemarin() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id) = seed_session(&pool, "open").await;
    let product_id = seed_product(&pool, "SKU-UJI-RESET-HARIAN", "10000.00", 10).await;

    let customer_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO customers (id, code, name) VALUES (?, 'CUST-UJI-RESET', 'Pelanggan Reset')",
    )
    .bind(customer_id.to_string())
    .execute(&pool)
    .await
    .expect("seed customer");

    let promotion_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotions (id, code, name, type, value, start_date, end_date, is_active, limit_per_customer, limit_reset_period) \
         VALUES (?, 'PROMO-RESET-HARIAN', 'Promo Reset Harian', 'percentage', 0, '2026-01-01 00:00:00', '2026-12-31 23:59:59', TRUE, 1, 'daily')",
    )
    .bind(promotion_id.to_string())
    .execute(&pool)
    .await
    .expect("seed promo");

    let reward_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotion_rewards (id, promotion_id, reward_type, target_type, target_id, reward_value) \
         VALUES (?, ?, 'discount_pct', 'cart_total', NULL, 10.00)",
    )
    .bind(reward_id.to_string())
    .bind(promotion_id.to_string())
    .execute(&pool)
    .await
    .expect("seed reward");

    // Pemakaian kemarin tidak dihitung karena reset harian.
    let log_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotion_usage_logs (id, promotion_id, customer_id, product_id, usage_date, qty_used) \
         VALUES (?, ?, ?, NULL, DATE_SUB(UTC_DATE(), INTERVAL 1 DAY), 1)",
    )
    .bind(log_id.to_string())
    .bind(promotion_id.to_string())
    .bind(customer_id.to_string())
    .execute(&pool)
    .await
    .expect("seed usage log kemarin");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "server_user_id": user_id,
            "customer_id": customer_id,
            "payment_method": "CASH",
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(response["data"]["discount_amount"], "1000.00");
}

#[tokio::test]
#[serial]
async fn invoice_tanpa_reset_limit_memblokir_pemakaian_kedua() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id) = seed_session(&pool, "open").await;
    let product_id = seed_product(&pool, "SKU-UJI-TANPA-RESET", "10000.00", 10).await;

    let customer_id = Uuid::now_v7();
    sqlx::query("INSERT INTO customers (id, code, name) VALUES (?, 'CUST-UJI-TANPA-RESET', 'Pelanggan Tanpa Reset')")
        .bind(customer_id.to_string())
        .execute(&pool)
        .await
        .expect("seed customer");

    let promotion_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotions (id, code, name, type, value, start_date, end_date, is_active, limit_per_customer) \
         VALUES (?, 'PROMO-TANPA-RESET', 'Promo Tanpa Reset', 'percentage', 0, '2026-01-01 00:00:00', '2026-12-31 23:59:59', TRUE, 1)",
    )
    .bind(promotion_id.to_string())
    .execute(&pool)
    .await
    .expect("seed promo");

    let reward_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotion_rewards (id, promotion_id, reward_type, target_type, target_id, reward_value) \
         VALUES (?, ?, 'discount_pct', 'cart_total', NULL, 10.00)",
    )
    .bind(reward_id.to_string())
    .bind(promotion_id.to_string())
    .execute(&pool)
    .await
    .expect("seed reward");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "server_user_id": user_id,
            "customer_id": customer_id,
            "payment_method": "CASH",
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "server_user_id": user_id,
            "customer_id": customer_id,
            "payment_method": "CASH",
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(response["data"]["discount_amount"], "0");
}

#[tokio::test]
#[serial]
async fn invoice_memisahkan_beban_promo_ke_supplier() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id) = seed_session(&pool, "open").await;
    let product_id = seed_product(&pool, "SKU-UJI-SPLIT-BEBAN", "10000.00", 10).await;

    let supplier_id = Uuid::now_v7();
    sqlx::query("INSERT INTO suppliers (id, code, name) VALUES (?, ?, 'Supplier Split')")
        .bind(supplier_id.to_string())
        .bind(format!("SUP-SPLIT-{}", supplier_id))
        .execute(&pool)
        .await
        .expect("seed supplier");

    let customer_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO customers (id, code, name) VALUES (?, 'CUST-UJI-SPLIT', 'Pelanggan Split')",
    )
    .bind(customer_id.to_string())
    .execute(&pool)
    .await
    .expect("seed customer");

    let promotion_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotions (id, code, name, type, value, start_date, end_date, is_active, sponsor_supplier_id, supplier_funding_pct) \
         VALUES (?, 'PROMO-SPLIT-BEBAN', 'Promo Split Beban', 'percentage', 0, '2026-01-01 00:00:00', '2026-12-31 23:59:59', TRUE, ?, 30.00)",
    )
    .bind(promotion_id.to_string())
    .bind(supplier_id.to_string())
    .execute(&pool)
    .await
    .expect("seed promo");

    let reward_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotion_rewards (id, promotion_id, reward_type, target_type, target_id, reward_value) \
         VALUES (?, ?, 'discount_pct', 'cart_total', NULL, 10.00)",
    )
    .bind(reward_id.to_string())
    .bind(promotion_id.to_string())
    .execute(&pool)
    .await
    .expect("seed reward");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "server_user_id": user_id,
            "customer_id": customer_id,
            "payment_method": "CASH",
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(response["data"]["discount_amount"], "1000.00");

    let store_burden: bigdecimal::BigDecimal =
        sqlx::query_scalar("SELECT store_burden FROM sales_item_promotions WHERE promotion_id = ?")
            .bind(promotion_id.to_string())
            .fetch_one(&pool)
            .await
            .expect("baca store burden");
    let supplier_burden: bigdecimal::BigDecimal = sqlx::query_scalar(
        "SELECT supplier_burden FROM sales_item_promotions WHERE promotion_id = ?",
    )
    .bind(promotion_id.to_string())
    .fetch_one(&pool)
    .await
    .expect("baca supplier burden");
    assert_eq!(store_burden.to_string(), "700.00");
    assert_eq!(supplier_burden.to_string(), "300.00");
}

#[tokio::test]
#[serial]
async fn invoice_menerapkan_reward_free_item() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id) = seed_session(&pool, "open").await;
    let product_id = seed_product(&pool, "SKU-UJI-FREEITEM", "10000.00", 10).await;

    let mut conn = pool.acquire().await.expect("conn");
    for statement in [
        "DELETE FROM sales_item_promotions",
        "DELETE FROM promotion_usage_logs",
        "DELETE FROM promotion_rewards",
        "DELETE FROM promotion_conditions",
        "DELETE FROM promotion_target_items",
        "DELETE FROM promotions_products",
        "DELETE FROM promotions",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(statement))
            .execute(&mut *conn)
            .await
            .expect("reset promo");
    }

    let promotion_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotions (id, code, name, type, value, start_date, end_date, is_active) \
         VALUES (?, 'PROMO-FREEITEM', 'Promo Free Item', 'percentage', 0, '2026-01-01 00:00:00', '2026-12-31 23:59:59', TRUE)",
    )
    .bind(promotion_id.to_string())
    .execute(&pool)
    .await
    .expect("seed promo");

    let reward_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotion_rewards (id, promotion_id, reward_type, target_type, target_id, reward_value) \
         VALUES (?, ?, 'free_item', 'cart_total', NULL, 1.00)",
    )
    .bind(reward_id.to_string())
    .bind(promotion_id.to_string())
    .execute(&pool)
    .await
    .expect("seed reward");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "server_user_id": user_id,
            "payment_method": "CASH",
            "items": [{ "product_id": product_id, "quantity": 2 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(response["data"]["subtotal"], "20000.00");
    assert_eq!(response["data"]["discount_amount"], "10000.00");
    assert_eq!(response["data"]["total_amount"], "10000.00");
}

#[tokio::test]
#[serial]
async fn invoice_menerapkan_reward_special_price() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id) = seed_session(&pool, "open").await;
    let product_id = seed_product(&pool, "SKU-UJI-SPECIAL", "10000.00", 10).await;

    let mut conn = pool.acquire().await.expect("conn");
    for statement in [
        "DELETE FROM sales_item_promotions",
        "DELETE FROM promotion_usage_logs",
        "DELETE FROM promotion_rewards",
        "DELETE FROM promotion_conditions",
        "DELETE FROM promotion_target_items",
        "DELETE FROM promotions_products",
        "DELETE FROM promotions",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(statement))
            .execute(&mut *conn)
            .await
            .expect("reset promo");
    }

    let promotion_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotions (id, code, name, type, value, start_date, end_date, is_active) \
         VALUES (?, 'PROMO-SPECIAL', 'Promo Special Price', 'percentage', 0, '2026-01-01 00:00:00', '2026-12-31 23:59:59', TRUE)",
    )
    .bind(promotion_id.to_string())
    .execute(&pool)
    .await
    .expect("seed promo");

    let reward_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotion_rewards (id, promotion_id, reward_type, target_type, target_id, reward_value) \
         VALUES (?, ?, 'special_price', 'cart_total', NULL, 7000.00)",
    )
    .bind(reward_id.to_string())
    .bind(promotion_id.to_string())
    .execute(&pool)
    .await
    .expect("seed reward");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "server_user_id": user_id,
            "payment_method": "CASH",
            "items": [{ "product_id": product_id, "quantity": 2 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(response["data"]["subtotal"], "20000.00");
    assert_eq!(response["data"]["discount_amount"], "6000.00");
    assert_eq!(response["data"]["total_amount"], "14000.00");
}

#[tokio::test]
#[serial]
async fn invoice_promo_mengikuti_prioritas_stack_dan_apply_multiple() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id) = seed_session(&pool, "open").await;
    let product_id = seed_product(&pool, "SKU-UJI-STACK", "10000.00", 10).await;

    let high = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotions (id, code, name, type, value, start_date, end_date, is_active, priority, is_stackable, apply_multiple) \
         VALUES (?, 'PROMO-HIGH', 'Promo High', 'percentage', 0, '2026-01-01 00:00:00', '2026-12-31 23:59:59', TRUE, 10, FALSE, FALSE)",
    )
    .bind(high.to_string())
    .execute(&pool)
    .await
    .expect("seed promo high");
    for value in ["10.00", "5.00"] {
        sqlx::query(
            "INSERT INTO promotion_rewards (id, promotion_id, reward_type, target_type, target_id, reward_value) \
             VALUES (?, ?, 'discount_pct', 'cart_total', NULL, ?)",
        )
        .bind(Uuid::now_v7().to_string())
        .bind(high.to_string())
        .bind(value)
        .execute(&pool)
        .await
        .expect("seed reward high");
    }

    let low = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotions (id, code, name, type, value, start_date, end_date, is_active, priority, is_stackable) \
         VALUES (?, 'PROMO-LOW', 'Promo Low', 'percentage', 0, '2026-01-01 00:00:00', '2026-12-31 23:59:59', TRUE, 5, TRUE)",
    )
    .bind(low.to_string())
    .execute(&pool)
    .await
    .expect("seed promo low");
    sqlx::query(
        "INSERT INTO promotion_rewards (id, promotion_id, reward_type, target_type, target_id, reward_value) \
         VALUES (?, ?, 'discount_pct', 'cart_total', NULL, 20.00)",
    )
    .bind(Uuid::now_v7().to_string())
    .bind(low.to_string())
    .execute(&pool)
    .await
    .expect("seed reward low");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);
    let invoice = || {
        json!({
            "pos_session_id": session_id,
            "server_user_id": user_id,
            "payment_method": "CASH",
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })
    };

    // Promo prioritas tertinggi tidak stackable: hanya reward pertamanya.
    let (status, response) =
        send(&app, "POST", "/api/v1/sales/pos-invoices", Some(invoice())).await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(response["data"]["discount_amount"], "1000.00");

    // Promo high kini stackable dan apply_multiple: semua reward ikut.
    sqlx::query("UPDATE promotions SET is_stackable = TRUE, apply_multiple = TRUE WHERE id = ?")
        .bind(high.to_string())
        .execute(&pool)
        .await
        .expect("update promo high");
    let (status, response) =
        send(&app, "POST", "/api/v1/sales/pos-invoices", Some(invoice())).await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(response["data"]["discount_amount"], "3500.00");

    // max_applications membatasi jumlah reward yang dipakai.
    sqlx::query("UPDATE promotions SET max_applications = 1 WHERE id = ?")
        .bind(high.to_string())
        .execute(&pool)
        .await
        .expect("update max applications");
    let (status, response) =
        send(&app, "POST", "/api/v1/sales/pos-invoices", Some(invoice())).await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(response["data"]["discount_amount"], "3000.00");
}

#[tokio::test]
#[serial]
async fn invoice_reward_tidak_berlaku_tidak_menghabiskan_jatah() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id) = seed_session(&pool, "open").await;
    let product_id = seed_product(&pool, "SKU-UJI-REWARD", "10000.00", 10).await;
    let other_product_id = seed_product(&pool, "SKU-UJI-OTHER", "5000.00", 10).await;

    let promotion_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotions (id, code, name, type, value, start_date, end_date, is_active, apply_multiple) \
         VALUES (?, 'PROMO-REWARD', 'Promo Reward', 'percentage', 0, '2026-01-01 00:00:00', '2026-12-31 23:59:59', TRUE, FALSE)",
    )
    .bind(promotion_id.to_string())
    .execute(&pool)
    .await
    .expect("seed promo");

    // Reward pertama tidak berlaku karena produknya tidak ada di keranjang.
    for (target_id, target_type, value) in [
        (Some(other_product_id), "product", "50.00"),
        (None, "cart_total", "10.00"),
    ] {
        sqlx::query(
            "INSERT INTO promotion_rewards (id, promotion_id, reward_type, target_type, target_id, reward_value) \
             VALUES (?, ?, 'discount_pct', ?, ?, ?)",
        )
        .bind(Uuid::now_v7().to_string())
        .bind(promotion_id.to_string())
        .bind(target_type)
        .bind(target_id.map(|id| id.to_string()))
        .bind(value)
        .execute(&pool)
        .await
        .expect("seed reward");
    }

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "server_user_id": user_id,
            "payment_method": "CASH",
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(response["data"]["discount_amount"], "1000.00");
}

#[tokio::test]
#[serial]
async fn invoice_reward_rounding_nol_tidak_menghabiskan_jatah() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id) = seed_session(&pool, "open").await;
    let product_id = seed_product(&pool, "SKU-UJI-ROUND", "10000.00", 10).await;

    let promotion_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotions (id, code, name, type, value, start_date, end_date, is_active, apply_multiple) \
         VALUES (?, 'PROMO-ROUND', 'Promo Rounding', 'percentage', 0, '2026-01-01 00:00:00', '2026-12-31 23:59:59', TRUE, FALSE)",
    )
    .bind(promotion_id.to_string())
    .execute(&pool)
    .await
    .expect("seed promo");

    // Reward pertama membulat menjadi 0.00, jadi tidak boleh memakai jatah.
    for (reward_type, value) in [("discount_fixed", "0.001"), ("discount_pct", "10.00")] {
        sqlx::query(
            "INSERT INTO promotion_rewards (id, promotion_id, reward_type, target_type, target_id, reward_value) \
             VALUES (?, ?, ?, 'cart_total', NULL, ?)",
        )
        .bind(Uuid::now_v7().to_string())
        .bind(promotion_id.to_string())
        .bind(reward_type)
        .bind(value)
        .execute(&pool)
        .await
        .expect("seed reward");
    }

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "server_user_id": user_id,
            "payment_method": "CASH",
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(response["data"]["discount_amount"], "1000.00");
}

#[tokio::test]
#[serial]
async fn invoice_promo_non_stackable_tanpa_diskon_tidak_memblokir() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id) = seed_session(&pool, "open").await;
    let product_id = seed_product(&pool, "SKU-UJI-BLOCK", "10000.00", 10).await;
    let other_product_id = seed_product(&pool, "SKU-UJI-BLOCK-OTHER", "5000.00", 10).await;

    // Promo prioritas tertinggi tidak memberi diskon karena produknya tidak ada.
    let high = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotions (id, code, name, type, value, start_date, end_date, is_active, priority, is_stackable) \
         VALUES (?, 'PROMO-BLOCK-HIGH', 'Promo Block High', 'percentage', 0, '2026-01-01 00:00:00', '2026-12-31 23:59:59', TRUE, 10, FALSE)",
    )
    .bind(high.to_string())
    .execute(&pool)
    .await
    .expect("seed promo high");
    sqlx::query(
        "INSERT INTO promotion_rewards (id, promotion_id, reward_type, target_type, target_id, reward_value) \
         VALUES (?, ?, 'discount_pct', 'product', ?, 50.00)",
    )
    .bind(Uuid::now_v7().to_string())
    .bind(high.to_string())
    .bind(other_product_id.to_string())
    .execute(&pool)
    .await
    .expect("seed reward high");

    // Promo prioritas lebih rendah harus tetap berlaku.
    let low = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotions (id, code, name, type, value, start_date, end_date, is_active, priority, is_stackable) \
         VALUES (?, 'PROMO-BLOCK-LOW', 'Promo Block Low', 'percentage', 0, '2026-01-01 00:00:00', '2026-12-31 23:59:59', TRUE, 5, FALSE)",
    )
    .bind(low.to_string())
    .execute(&pool)
    .await
    .expect("seed promo low");
    sqlx::query(
        "INSERT INTO promotion_rewards (id, promotion_id, reward_type, target_type, target_id, reward_value) \
         VALUES (?, ?, 'discount_pct', 'cart_total', NULL, 10.00)",
    )
    .bind(Uuid::now_v7().to_string())
    .bind(low.to_string())
    .execute(&pool)
    .await
    .expect("seed reward low");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "server_user_id": user_id,
            "payment_method": "CASH",
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(response["data"]["discount_amount"], "1000.00");
}

#[tokio::test]
#[serial]
async fn void_menolak_sesi_tutup() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id) = seed_session(&pool, "open").await;
    let product_id = seed_product(&pool, "SKU-UJI-VOID-TUTUP", "10000.00", 10).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "server_user_id": user_id,
            "payment_method": "CASH",
            "items": [{ "product_id": product_id, "quantity": 2 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    let invoice_id = response["data"]["id"]
        .as_str()
        .expect("id invoice")
        .to_string();

    sqlx::query("UPDATE pos_sessions SET status = 'closed' WHERE id = ?")
        .bind(session_id.to_string())
        .execute(&pool)
        .await
        .expect("tutup sesi");

    let (status, response) = send(
        &app,
        "POST",
        &format!("/api/v1/sales/pos-invoices/{invoice_id}/void"),
        Some(json!({ "voided_by_id": user_id, "void_reason": "batal" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{response}");
    assert_eq!(response["errors"][0]["code"], "ERR_CONFLICT");
    assert_eq!(stock_of(&pool, product_id).await, 8, "stok tidak berubah");
}

#[tokio::test]
#[serial]
async fn void_invoice_mengembalikan_expected_cash() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id) = seed_session(&pool, "open").await;
    sqlx::query(
        "UPDATE pos_sessions SET start_cash = 100000.00, expected_cash = 100000.00 WHERE id = ?",
    )
    .bind(session_id.to_string())
    .execute(&pool)
    .await
    .expect("isi kas awal");
    let product_id = seed_product(&pool, "SKU-UJI-VOID", "10000.00", 10).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "server_user_id": user_id,
            "payment_method": "CASH",
            "items": [{ "product_id": product_id, "quantity": 2 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    let invoice_id = response["data"]["id"].as_str().expect("id invoice");

    let (status, _resp) = send(
        &app,
        "POST",
        &format!("/api/v1/sales/pos-invoices/{invoice_id}/void"),
        Some(json!({ "voided_by_id": user_id, "void_reason": "salah input" })),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // Jurnal pembalik dibuat dan jejak audit void tersimpan.
    let reversal: i64 = sqlx::query_scalar(
        "SELECT CAST(COUNT(*) AS SIGNED) FROM journal_entries \
         WHERE reference_number = ?",
    )
    .bind(format!("VOID-POS-{invoice_id}"))
    .fetch_one(&pool)
    .await
    .expect("hitung jurnal pembalik");
    assert_eq!(reversal, 1, "jurnal pembalik void harus ada");
    let (voided_by, reason): (Option<String>, Option<String>) =
        sqlx::query_as("SELECT voided_by_id, void_reason FROM pos_invoices WHERE id = ?")
            .bind(invoice_id)
            .fetch_one(&pool)
            .await
            .expect("baca jejak void");
    assert_eq!(voided_by.as_deref(), Some(user_id.to_string().as_str()));
    assert_eq!(reason.as_deref(), Some("salah input"));

    // Jejak audit void terlihat di respons detail invoice.
    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/sales/pos-invoices/{invoice_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["status"], "void");
    assert_eq!(
        response["data"]["voided_by_id"].as_str(),
        Some(user_id.to_string().as_str())
    );
    assert_eq!(response["data"]["void_reason"], "salah input");
    assert!(response["data"]["voided_at"].is_string());

    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/sales/pos-sessions/{session_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["expected_cash"], "100000.00");

    // void kedua ditolak.
    let (status, _) = send(
        &app,
        "POST",
        &format!("/api/v1/sales/pos-invoices/{invoice_id}/void"),
        Some(json!({ "voided_by_id": user_id, "void_reason": "lagi" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
}

#[tokio::test]
#[serial]
async fn x_report_melewatkan_invoice_void() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id) = seed_session(&pool, "open").await;
    let product_id = seed_product(&pool, "SKU-UJI-XR", "10000.00", 10).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "server_user_id": user_id,
            "payment_method": "CASH",
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    let invoice_id = response["data"]["id"].as_str().expect("id invoice");

    // void invoice
    let (status, _) = send(
        &app,
        "POST",
        &format!("/api/v1/sales/pos-invoices/{invoice_id}/void"),
        Some(json!({ "voided_by_id": user_id, "void_reason": "batal" })),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/sales/pos-sessions/{session_id}/x-report"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["data"]["total_transactions"], 0);
    assert_eq!(response["data"]["net_sales"], "0");
}
