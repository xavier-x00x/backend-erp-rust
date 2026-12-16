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

/// Kuantitas pada respons berupa string desimal.
fn quantity_value(value: &Value) -> f64 {
    value
        .as_str()
        .expect("kuantitas berupa string")
        .parse()
        .expect("kuantitas desimal")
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
        "DELETE FROM pos_returns",
        "DELETE FROM pos_invoices",
        "DELETE FROM pos_sessions",
        "DELETE FROM pos_registers",
        "DELETE FROM products WHERE sku LIKE 'SKU-UJI-%'",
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

async fn seed_accounts(pool: &MySqlPool) {
    for (id, code, name) in [
        ("00000000-0000-4000-8000-0000000007b1", "1-1000", "Kas"),
        ("00000000-0000-4000-8000-0000000007b2", "1-1100", "Bank"),
        (
            "00000000-0000-4000-8000-0000000007b3",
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

async fn seed_session(pool: &MySqlPool, start_cash: &str) -> (Uuid, Uuid, Uuid) {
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

    let cash = BigDecimal::from_str(start_cash).expect("kas valid");
    let session_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO pos_sessions (id, pos_register_id, warehouse_id, user_id, start_cash, expected_cash, \
         status) VALUES (?, ?, ?, ?, ?, ?, 'open')",
    )
    .bind(session_id.to_string())
    .bind(register_id.to_string())
    .bind(warehouse_id.to_string())
    .bind(user_id.to_string())
    .bind(&cash)
    .bind(&cash)
    .execute(pool)
    .await
    .expect("seed sesi");

    (session_id, user_id, warehouse_id)
}

async fn seed_product(pool: &MySqlPool, price: &str, stock: i32) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO products (id, sku, name, price, is_active) \
         VALUES (?, ?, 'Produk Uji', ?, TRUE)",
    )
    .bind(id.to_string())
    .bind(format!("SKU-UJI-{id}"))
    .bind(BigDecimal::from_str(price).expect("harga valid"))
    .execute(pool)
    .await
    .expect("seed produk");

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

async fn expected_cash(pool: &MySqlPool, session_id: Uuid) -> BigDecimal {
    sqlx::query_scalar("SELECT expected_cash FROM pos_sessions WHERE id = ?")
        .bind(session_id.to_string())
        .fetch_one(pool)
        .await
        .expect("baca kas")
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
async fn retur_tunai_mengembalikan_stok_jurnal_dan_kas() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id, _) = seed_session(&pool, "100000.00").await;
    let product_id = seed_product(&pool, "10000.00", 5).await;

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
            "items": [{ "product_id": product_id, "quantity": 3 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    let invoice_id = response["data"]["id"].as_str().expect("id ada").to_string();
    assert_eq!(stock_of(&pool, product_id).await, 2);
    assert_eq!(
        expected_cash(&pool, session_id).await,
        BigDecimal::from_str("130000.00").expect("valid")
    );

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-returns",
        Some(json!({
            "pos_invoice_id": invoice_id,
            "reason": "  rusak  ",
            "items": [{ "product_id": product_id, "quantity": 2 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(response["data"]["total_amount"], "20000.00");
    assert_eq!(response["data"]["reason"], "rusak");
    assert_eq!(response["data"]["status"], "posted");
    assert_eq!(response["data"]["items"][0]["quantity"], "2.000");
    assert_eq!(response["data"]["items"][0]["refund_amount"], "20000.00");
    let return_id = response["data"]["id"].as_str().expect("id ada").to_string();

    assert_eq!(stock_of(&pool, product_id).await, 4, "stok kembali");
    assert_eq!(
        expected_cash(&pool, session_id).await,
        BigDecimal::from_str("110000.00").expect("valid"),
        "kas sesi berkurang sebesar refund"
    );

    let credit: Option<BigDecimal> = sqlx::query_scalar(
        "SELECT SUM(jel.credit) FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.journal_entry_id \
         WHERE je.reference_number = ?",
    )
    .bind(format!("POS-RET-{return_id}"))
    .fetch_one(&pool)
    .await
    .expect("baca jurnal");
    assert_eq!(
        credit,
        Some(BigDecimal::from_str("20000.00").expect("valid"))
    );

    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/sales/pos-returns/{return_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        response["data"]["items"].as_array().expect("array").len(),
        1
    );

    let (status, response) = send(&app, "GET", "/api/v1/sales/pos-returns", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"].as_array().expect("array").len(), 1);

    // Retur sisa satu barang: seluruh invoice sudah diretur.
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-returns",
        Some(json!({
            "pos_invoice_id": invoice_id,
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(stock_of(&pool, product_id).await, 5);
    assert_eq!(
        expected_cash(&pool, session_id).await,
        BigDecimal::from_str("100000.00").expect("valid")
    );
}

#[tokio::test]
#[serial]
async fn retur_penuh_invoice_berdiskon_tidak_melebihi_total() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id, _) = seed_session(&pool, "100000.00").await;
    let product_id = seed_product(&pool, "10000.00", 5).await;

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
            "discount_amount": "3000.00",
            "items": [{ "product_id": product_id, "quantity": 3 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(response["data"]["subtotal"], "30000.00");
    assert_eq!(response["data"]["total_amount"], "27000.00");
    let invoice_id = response["data"]["id"].as_str().expect("id ada").to_string();
    assert_eq!(
        expected_cash(&pool, session_id).await,
        BigDecimal::from_str("127000.00").expect("valid")
    );

    // Dua dari tiga barang: refund ikut dipotong diskon (2/3 × 27000).
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-returns",
        Some(json!({
            "pos_invoice_id": invoice_id,
            "items": [{ "product_id": product_id, "quantity": 2 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(response["data"]["total_amount"], "18000.00");
    assert_eq!(
        expected_cash(&pool, session_id).await,
        BigDecimal::from_str("109000.00").expect("valid")
    );

    // Sisa satu barang: refund 9000, total retur pas 27000 = total invoice.
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-returns",
        Some(json!({
            "pos_invoice_id": invoice_id,
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(response["data"]["total_amount"], "9000.00");

    assert_eq!(stock_of(&pool, product_id).await, 5, "stok kembali penuh");
    assert_eq!(
        expected_cash(&pool, session_id).await,
        BigDecimal::from_str("100000.00").expect("valid"),
        "kas sesi kembali ke kas awal"
    );

    let returned: BigDecimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(total_amount), 0) FROM pos_returns WHERE pos_invoice_id = ?",
    )
    .bind(&invoice_id)
    .fetch_one(&pool)
    .await
    .expect("baca total retur");
    assert_eq!(returned, BigDecimal::from_str("27000.00").expect("valid"));
}

#[tokio::test]
#[serial]
async fn retur_berulang_membagi_diskon_tanpa_sisa_sen() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id, _) = seed_session(&pool, "100000.00").await;
    let product_id = seed_product(&pool, "10000.00", 5).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    // Neto 20000 untuk 3 barang: 6666.666... per barang, tidak bulat.
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "server_user_id": user_id,
            "payment_method": "CASH",
            "discount_amount": "10000.00",
            "items": [{ "product_id": product_id, "quantity": 3 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(response["data"]["total_amount"], "20000.00");
    let invoice_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let mut refunds = Vec::new();
    for _ in 0..3 {
        let (status, response) = send(
            &app,
            "POST",
            "/api/v1/sales/pos-returns",
            Some(json!({
                "pos_invoice_id": invoice_id,
                "items": [{ "product_id": product_id, "quantity": 1 }]
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{response}");
        refunds.push(
            response["data"]["total_amount"]
                .as_str()
                .expect("nominal ada")
                .to_string(),
        );
    }

    // Baris terakhir menyerap selisih sen sehingga total tetap 20000.
    assert_eq!(refunds, vec!["6666.67", "6666.67", "6666.66"]);
    assert_eq!(
        expected_cash(&pool, session_id).await,
        BigDecimal::from_str("100000.00").expect("valid")
    );

    // Semua barang sudah diretur: retur berikutnya ditolak walau stok ada.
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-returns",
        Some(json!({
            "pos_invoice_id": invoice_id,
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");
}

#[tokio::test]
#[serial]
async fn detail_invoice_memuat_retur_dan_sisa_yang_bisa_diretur() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id, _) = seed_session(&pool, "100000.00").await;
    let product_id = seed_product(&pool, "10000.00", 5).await;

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
            "items": [{ "product_id": product_id, "quantity": 3 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    let invoice_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-returns",
        Some(json!({
            "pos_invoice_id": invoice_id,
            "items": [{ "product_id": product_id, "quantity": 2 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    let return_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/sales/pos-invoices/{invoice_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    let returns = response["data"]["returns"]
        .as_array()
        .expect("daftar retur ada");
    assert_eq!(returns.len(), 1);
    assert_eq!(returns[0]["id"], return_id);
    assert_eq!(returns[0]["items"][0]["product_id"], product_id.to_string());
    assert_eq!(returns[0]["items"][0]["quantity"], "2.000");

    let purchased = quantity_value(&response["data"]["items"][0]["quantity"]);
    let returned: f64 = returns
        .iter()
        .flat_map(|retur| retur["items"].as_array().expect("baris retur"))
        .filter(|item| item["product_id"] == product_id.to_string())
        .map(|item| quantity_value(&item["quantity"]))
        .sum();
    assert!(returned <= purchased, "retur tidak melebihi pembelian");
    assert_eq!(purchased - returned, 1.0, "sisa yang masih bisa diretur");
}

#[tokio::test]
#[serial]
async fn retur_menolak_melebihi_pembelian_dan_sesi_tutup() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id, _) = seed_session(&pool, "0.00").await;
    let product_id = seed_product(&pool, "10000.00", 5).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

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
    let invoice_id = response["data"]["id"].as_str().expect("id ada").to_string();
    let expected_before = expected_cash(&pool, session_id).await;

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-returns",
        Some(json!({
            "pos_invoice_id": invoice_id,
            "items": [{ "product_id": product_id, "quantity": 2 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");
    assert_eq!(stock_of(&pool, product_id).await, 4, "stok tidak berubah");

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-returns",
        Some(json!({
            "pos_invoice_id": Uuid::now_v7(),
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(response["errors"][0]["code"], "ERR_NOT_FOUND");

    // Retur non-tunai tidak mengubah kas sesi.
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-returns",
        Some(json!({
            "pos_invoice_id": invoice_id,
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(expected_cash(&pool, session_id).await, expected_before);

    // Invoice lain untuk uji sesi tutup.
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
    let second_invoice = response["data"]["id"].as_str().expect("id ada").to_string();

    sqlx::query("UPDATE pos_sessions SET status = 'closed' WHERE id = ?")
        .bind(session_id.to_string())
        .execute(&pool)
        .await
        .expect("tutup sesi");

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-returns",
        Some(json!({
            "pos_invoice_id": second_invoice,
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(response["errors"][0]["code"], "ERR_CONFLICT");
}

#[tokio::test]
#[serial]
async fn retur_menolak_invoice_void() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id, _) = seed_session(&pool, "0.00").await;
    let product_id = seed_product(&pool, "10000.00", 5).await;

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
    let invoice_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, _) = send(
        &app,
        "POST",
        &format!("/api/v1/sales/pos-invoices/{invoice_id}/void"),
        Some(json!({ "voided_by_id": user_id, "void_reason": "salah input" })),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(
        stock_of(&pool, product_id).await,
        5,
        "void mengembalikan stok"
    );

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-returns",
        Some(json!({
            "pos_invoice_id": invoice_id,
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{response}");
    assert_eq!(response["errors"][0]["code"], "ERR_CONFLICT");
    assert_eq!(stock_of(&pool, product_id).await, 5, "stok tidak berubah");
}

#[tokio::test]
#[serial]
async fn void_menolak_invoice_yang_sudah_diretur() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    seed_accounts(&pool).await;
    let (session_id, user_id, _) = seed_session(&pool, "0.00").await;
    let product_id = seed_product(&pool, "10000.00", 5).await;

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
    let invoice_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-returns",
        Some(json!({
            "pos_invoice_id": invoice_id,
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(
        stock_of(&pool, product_id).await,
        4,
        "retur mengembalikan 1"
    );

    let (status, response) = send(
        &app,
        "POST",
        &format!("/api/v1/sales/pos-invoices/{invoice_id}/void"),
        Some(json!({ "voided_by_id": user_id, "void_reason": "batal" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{response}");
    assert_eq!(response["errors"][0]["code"], "ERR_CONFLICT");
    assert_eq!(
        stock_of(&pool, product_id).await,
        4,
        "stok tidak berubah lagi"
    );
}
