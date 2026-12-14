use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use sales::presentation::routes::router;
use serde_json::{Value, json};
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
        .expect("fk off");
    for stmt in [
        "DELETE FROM pos_return_items",
        "DELETE FROM pos_returns",
        "DELETE FROM pos_invoice_items",
        "DELETE FROM pos_invoices",
        "DELETE FROM pos_sessions",
        "DELETE FROM pos_registers",
        "DELETE FROM products WHERE sku LIKE 'SKU-RPTZ%'",
        "DELETE FROM users WHERE email LIKE 'uji-%'",
    ] {
        let _ = sqlx::query(stmt).execute(&mut *conn).await;
    }
    sqlx::query("SET FOREIGN_KEY_CHECKS = 1")
        .execute(&mut *conn)
        .await
        .expect("fk on");
}

async fn seed_register(pool: &MySqlPool, code: &str) -> (Uuid, Uuid) {
    let warehouse_id = Uuid::now_v7();
    sqlx::query("INSERT INTO warehouses (id, name, code) VALUES (?, 'Gudang Uji', ?)")
        .bind(warehouse_id.to_string())
        .bind(format!("WH-{}", warehouse_id))
        .execute(pool)
        .await
        .expect("seed gudang");
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO pos_registers (id, name, code, status, starting_cash, warehouse_id) VALUES (?, 'Kasir Uji', ?, 'active', 0, ?)")
        .bind(id.to_string())
        .bind(code)
        .bind(warehouse_id.to_string())
        .execute(pool)
        .await
        .expect("seed register");
    (id, warehouse_id)
}

async fn seed_user(pool: &MySqlPool) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO users (id, email, password_hash, full_name, is_active, role) VALUES (?, ?, 'hash-uji', 'Kasir Uji', TRUE, 'admin')")
        .bind(id.to_string())
        .bind(format!("uji-{id}@contoh.id"))
        .execute(pool)
        .await
        .expect("seed user");
    id
}

async fn seed_product(pool: &MySqlPool, sku: &str, price: &str, warehouse_id: Uuid) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO products (id, sku, name, price, is_active, stock_quantity) VALUES (?, ?, 'Produk Uji', ?, TRUE, 100)")
        .bind(id.to_string())
        .bind(sku)
        .bind(price)
        .execute(pool)
        .await
        .expect("seed product");
    let _ = sqlx::query(
        "INSERT INTO inventory_stocks (id, warehouse_id, product_id, quantity, average_buy_price) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(Uuid::now_v7().to_string())
    .bind(warehouse_id.to_string())
    .bind(id.to_string())
    .bind("100")
    .bind("0")
    .execute(pool)
    .await;
    id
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
async fn z_report_menghitung_sesi() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let (register_id, warehouse_id) = seed_register(&pool, "POS-Z").await;
    let user_id = seed_user(&pool).await;
    let product_id = seed_product(&pool, "SKU-RPTZ-1", "10000.00", warehouse_id).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    // buka sesi
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-sessions",
        Some(json!({
            "pos_register_id": register_id,
            "user_id": user_id,
            "start_cash": "50000.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let session_id = response["data"]["id"].as_str().unwrap().to_string();

    // invoice tunai
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "payment_method": "CASH",
            "items": [{ "product_id": product_id, "quantity": 2 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    // invoice non-tunai
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "payment_method": "CARD",
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let invoice_id = response["data"]["id"].as_str().unwrap().to_string();

    // retur
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-returns",
        Some(json!({
            "pos_invoice_id": invoice_id,
            "items": [{ "product_id": product_id, "quantity": 1 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    // tutup sesi
    let (status, _) = send(
        &app,
        "POST",
        &format!("/api/v1/sales/pos-sessions/{session_id}/close"),
        Some(json!({ "actual_cash": "65000.00" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // z-report
    let (status, report) = send(
        &app,
        "GET",
        &format!("/api/v1/sales/pos-sessions/{session_id}/z-report"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(report["data"]["session_id"], session_id);
    assert_eq!(report["data"]["status"], "closed");
    assert_eq!(report["data"]["total_transactions"], 2);
    assert_eq!(report["data"]["total_cash_sales"], "20000.00");
    assert_eq!(report["data"]["total_non_cash_sales"], "10000.00");
    assert_eq!(report["data"]["net_sales"], "30000.00");
    assert_eq!(report["data"]["actual_ending_cash"], "65000.00");
    assert!(report["data"]["payments"].as_array().unwrap().len() >= 2);

    // sesi tidak ada -> 404
    let (status, _) = send(
        &app,
        "GET",
        &format!("/api/v1/sales/pos-sessions/{}/z-report", Uuid::now_v7()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
#[serial]
async fn sales_report_summary_menghitung() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let (register_id, warehouse_id) = seed_register(&pool, "POS-S").await;
    let user_id = seed_user(&pool).await;
    let product_id = seed_product(&pool, "SKU-RPTZ-2", "5000.00", warehouse_id).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-sessions",
        Some(json!({
            "pos_register_id": register_id,
            "user_id": user_id,
            "start_cash": "0"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let session_id = response["data"]["id"].as_str().unwrap().to_string();

    let _ = send(
        &app,
        "POST",
        "/api/v1/sales/pos-invoices",
        Some(json!({
            "pos_session_id": session_id,
            "payment_method": "CASH",
            "items": [{ "product_id": product_id, "quantity": 2 }],
            "tax_amount": "1000.00"
        })),
    )
    .await;
    let (status, response) = send(
        &app,
        "GET",
        "/api/v1/sales/reports/summary?start_date=2026-12-01&end_date=2026-12-31",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["total_transactions"], 1);
    assert_eq!(response["data"]["total_sales"], "11000.00");
    assert_eq!(response["data"]["total_tax"], "1000.00");
    assert_eq!(response["data"]["total_refunds"], "0");
    assert_eq!(response["data"]["net_sales"], "11000.00");

    // rentang tidak valid
    let (status, _) = send(
        &app,
        "GET",
        "/api/v1/sales/reports/summary?start_date=2026-12-31&end_date=2026-12-01",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}
