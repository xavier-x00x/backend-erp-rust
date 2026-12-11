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
         (SELECT id FROM journal_entries WHERE reference_number LIKE 'POS-%')",
        "DELETE FROM journal_entries WHERE reference_number LIKE 'POS-%'",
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
    let register_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO pos_registers (id, name, code, status, starting_cash) \
         VALUES (?, 'Kasir Uji', 'POS-UJI', 'active', 0)",
    )
    .bind(register_id.to_string())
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
        "INSERT INTO pos_sessions (id, pos_register_id, user_id, start_cash, expected_cash, \
         status) VALUES (?, ?, ?, 0, 0, ?)",
    )
    .bind(session_id.to_string())
    .bind(register_id.to_string())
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
        "INSERT INTO products (id, sku, name, price, stock_quantity, is_active) \
         VALUES (?, ?, 'Produk Uji', ?, ?, TRUE)",
    )
    .bind(id.to_string())
    .bind(sku)
    .bind(BigDecimal::from_str(price).expect("harga valid"))
    .bind(stock)
    .execute(pool)
    .await
    .expect("seed produk");

    id
}

async fn stock_of(pool: &MySqlPool, product_id: Uuid) -> i32 {
    sqlx::query_scalar("SELECT stock_quantity FROM products WHERE id = ?")
        .bind(product_id.to_string())
        .fetch_one(pool)
        .await
        .expect("baca stok")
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
    assert_eq!(response["data"]["status"], "open");
    assert_eq!(response["data"]["items"][0]["quantity"], 2);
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

    let times_used: i32 = sqlx::query_scalar(
        "SELECT times_used FROM promotions WHERE id = ?",
    )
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
        send(&app1, "POST", "/api/v1/sales/pos-invoices", Some(body.clone())),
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

    let invoice_count: i64 = sqlx::query_scalar("SELECT CAST(COUNT(*) AS SIGNED) FROM pos_invoices")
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
