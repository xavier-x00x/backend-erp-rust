//! Test persetujuan over-receive lewat PIN modul identity.
//!
//! Alur: penerimaan melebihi pesanan ditolak → disetujui dengan PIN salah
//! ditolak → disetujui dengan PIN benar → baris melebihi pesanan diterima dan
//! diposting.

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
const PIN: &str = "123456";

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
         (SELECT id FROM journal_entries WHERE reference_number LIKE 'GR-OVR%')",
        "DELETE FROM journal_entries WHERE reference_number LIKE 'GR-OVR%'",
        "DELETE FROM goods_receipt_items WHERE goods_receipt_id IN \
         (SELECT id FROM goods_receipts WHERE reference_number LIKE 'GR-OVR%')",
        "DELETE FROM goods_receipts WHERE reference_number LIKE 'GR-OVR%'",
        "DELETE FROM purchase_order_items WHERE purchase_order_id IN \
         (SELECT id FROM purchase_orders WHERE reference_number LIKE 'PO-OVR%')",
        "DELETE FROM purchase_orders WHERE reference_number LIKE 'PO-OVR%'",
        "DELETE FROM suppliers WHERE code LIKE 'SUP-OVR%'",
        "DELETE FROM warehouses WHERE code LIKE 'WH-OVR%'",
        "DELETE FROM products WHERE sku LIKE 'SKU-OVR%'",
        "DELETE FROM users WHERE email LIKE 'ovr-%'",
    ] {
        sqlx::query(statement)
            .execute(&mut *conn)
            .await
            .expect("reset tabel over-receive");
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

async fn seed_user(pool: &MySqlPool, email: &str, pin: Option<&str>) -> String {
    let id = uuid::Uuid::now_v7().to_string();
    let password_hash =
        shared::password::hash_password("rahasia123").expect("hash password harus sukses");
    let pin_hash = pin.map(|pin| shared::password::hash_password(pin).expect("hash PIN sukses"));

    sqlx::query(
        "INSERT INTO users (id, email, password_hash, pin_hash, full_name, is_active, role) \
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(email)
    .bind(password_hash)
    .bind(pin_hash)
    .bind("Approver Uji")
    .bind(true)
    .bind("admin")
    .execute(pool)
    .await
    .expect("seed user harus sukses");

    id
}

async fn approve(
    app: &Router,
    receipt_id: &str,
    approver_id: &str,
    pin: &str,
) -> (StatusCode, Value) {
    send(
        app,
        "POST",
        &format!("/api/v1/purchasing/goods-receipts/{receipt_id}/approve-over-receive"),
        Some(json!({ "approver_id": approver_id, "pin": pin })),
    )
    .await
}

/// Menyiapkan pesanan yang sudah disetujui beserta satu penerimaan pending.
async fn siapkan_penerimaan(app: &Router, pool: &MySqlPool, prefix: &str) -> (String, String) {
    let (status, response) = send(
        app,
        "POST",
        "/api/v1/purchasing/suppliers",
        Some(json!({
            "code": format!("SUP-{prefix}-1"),
            "name": format!("PT {prefix}")
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let supplier_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let warehouse_id = uuid::Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO warehouses (id, name, code) VALUES (?, ?, ?)")
        .bind(&warehouse_id)
        .bind(format!("Gudang {prefix}"))
        .bind(format!("WH-{prefix}-1"))
        .execute(pool)
        .await
        .expect("seed gudang harus sukses");

    let (status, response) = send(
        app,
        "POST",
        "/api/v1/purchasing/purchase-orders",
        Some(json!({
            "supplier_id": supplier_id,
            "reference_number": format!("PO-{prefix}-1"),
            "total_amount": "20.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let order_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, _) = send(
        app,
        "POST",
        &format!("/api/v1/purchasing/purchase-orders/{order_id}/approve"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, response) = send(
        app,
        "POST",
        "/api/v1/purchasing/goods-receipts",
        Some(json!({
            "purchase_order_id": order_id,
            "reference_number": format!("GR-{prefix}-1"),
            "warehouse_id": warehouse_id
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    (
        response["data"]["id"].as_str().expect("id ada").to_string(),
        order_id,
    )
}

#[tokio::test]
#[serial]
async fn pin_salah_berulang_mengunci_persetujuan() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router(&state).with_state(state.clone()).layer(axum::middleware::from_fn(|mut req: axum::http::Request<axum::body::Body>, next: axum::middleware::Next| async move {
        req.extensions_mut().insert(shared::middleware::AuthUser { user_id: uuid::Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap(), role: "admin".to_string(), store_id: None });
        next.run(req).await
    }));
    let approver_id = seed_user(&pool, "ovr-lock@contoh.com", Some(PIN)).await;
    let (receipt_id, _) = siapkan_penerimaan(&app, &pool, "OVR-LCK").await;

    // Lima PIN salah masih dijawab 401, bukan 429.
    for _ in 0..5 {
        let (status, response) = approve(&app, &receipt_id, &approver_id, "000000").await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(response["errors"][0]["code"], "ERR_UNAUTHORIZED");
    }

    // Percobaan keenam mengunci PIN: 429, juga untuk PIN yang benar.
    let (status, response) = approve(&app, &receipt_id, &approver_id, PIN).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(response["errors"][0]["code"], "ERR_RATE_LIMITED");

    // Penerimaan tetap belum disetujui.
    let disetujui: bool =
        sqlx::query_scalar("SELECT is_over_received_override FROM goods_receipts WHERE id = ?")
            .bind(&receipt_id)
            .fetch_one(&pool)
            .await
            .expect("status penerimaan terbaca");
    assert!(!disetujui);

    // Hitungan salah dan waktu kunci tersimpan di baris user.
    let (percobaan, locked_until): (i32, Option<String>) = sqlx::query_as(
        "SELECT pin_failed_attempts, DATE_FORMAT(pin_locked_until, '%Y-%m-%d %H:%i:%s') \
         FROM users WHERE id = ?",
    )
    .bind(&approver_id)
    .fetch_one(&pool)
    .await
    .expect("keadaan PIN terbaca");
    assert_eq!(percobaan, 5);
    assert!(
        locked_until.is_some(),
        "PIN harus terkunci setelah lima percobaan salah"
    );

    reset_all(&pool).await;
}

#[tokio::test]
#[serial]
async fn over_receive_disetujui_dengan_pin() {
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
        req.extensions_mut().insert(shared::middleware::AuthUser { user_id: uuid::Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap(), role: "admin".to_string(), store_id: None });
        next.run(req).await
    }));

    let approver_id = seed_user(&pool, "ovr-approver@contoh.com", Some(PIN)).await;
    let no_pin_id = seed_user(&pool, "ovr-tanpa-pin@contoh.com", None).await;

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/suppliers",
        Some(json!({ "code": "SUP-OVR-1", "name": "PT Over" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let supplier_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let product_id = uuid::Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO products (id, sku, name) VALUES (?, ?, ?)")
        .bind(&product_id)
        .bind("SKU-OVR-1")
        .bind("Produk Over")
        .execute(&pool)
        .await
        .expect("seed produk harus sukses");

    let warehouse_id = uuid::Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO warehouses (id, name, code) VALUES (?, ?, ?)")
        .bind(&warehouse_id)
        .bind("Gudang Over")
        .bind("WH-OVR-1")
        .execute(&pool)
        .await
        .expect("seed gudang harus sukses");

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-orders",
        Some(json!({
            "supplier_id": supplier_id,
            "reference_number": "PO-OVR-1",
            "total_amount": "20.00"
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
            "quantity": 2,
            "unit_price": "10.00",
            "total_price": "20.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let order_item_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/goods-receipts",
        Some(json!({
            "purchase_order_id": order_id,
            "reference_number": "GR-OVR-1",
            "warehouse_id": warehouse_id
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let receipt_id = response["data"]["id"].as_str().expect("id ada").to_string();
    assert_eq!(response["data"]["is_over_received_override"], false);
    assert!(response["data"]["override_approved_by"].is_null());

    let receive = |quantity: i32| {
        let app = app.clone();
        let receipt_id = receipt_id.clone();
        let order_item_id = order_item_id.clone();
        let product_id = product_id.clone();
        async move {
            send(
                &app,
                "POST",
                "/api/v1/purchasing/goods-receipt-items",
                Some(json!({
                    "goods_receipt_id": receipt_id,
                    "purchase_order_item_id": order_item_id,
                    "product_id": product_id,
                    "quantity": quantity,
                    "unit_price": "10.00",
                    "total_price": format!("{}.00", quantity * 10)
                })),
            )
            .await
        }
    };

    // Tanpa persetujuan, jumlah di atas pesanan ditolak.
    let (status, response) = receive(3).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    // PIN salah ditolak dan tidak mengubah penerimaan.
    let (status, response) = approve(&app, &receipt_id, &approver_id, "000000").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(response["errors"][0]["code"], "ERR_UNAUTHORIZED");

    // User tanpa PIN juga ditolak.
    let (status, _) = approve(&app, &receipt_id, &no_pin_id, PIN).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // PIN salah bentuk ditolak.
    let (status, _) = approve(&app, &receipt_id, &approver_id, "12ab").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Penerimaan yang tidak ada memberi 404.
    let (status, _) = approve(&app, &uuid::Uuid::now_v7().to_string(), &approver_id, PIN).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // PIN benar: penerimaan disetujui.
    let (status, response) = approve(&app, &receipt_id, &approver_id, PIN).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["is_over_received_override"], true);
    assert_eq!(response["data"]["override_approved_by"], approver_id);

    // Sekarang baris melebihi pesanan diterima.
    let (status, response) = receive(3).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(response["data"]["received_quantity"], "3.000");

    let (status, response) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/goods-receipts/{receipt_id}/post"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["is_over_received_override"], true);

    assert_eq!(stock(&pool, &product_id).await, 3);

    // Sisa pesanan tidak pernah negatif.
    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/purchasing/purchase-order-items?purchase_order_id={order_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"][0]["received_quantity"], "3.000");
    assert_eq!(response["data"][0]["remaining_quantity"], "0");

    // Persetujuan pada penerimaan yang sudah diposting ditolak.
    let (status, response) = approve(&app, &receipt_id, &approver_id, PIN).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(response["errors"][0]["code"], "ERR_CONFLICT");

    reset_all(&pool).await;
}
