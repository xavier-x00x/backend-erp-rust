use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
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
         (SELECT id FROM journal_entries WHERE reference_number LIKE 'ALLOC-%')",
        "DELETE FROM journal_entries WHERE reference_number LIKE 'ALLOC-%'",
        "DELETE FROM purchase_invoice_items WHERE purchase_invoice_id IN \
         (SELECT id FROM purchase_invoices WHERE invoice_number LIKE 'ALLOC-%')",
        "DELETE FROM purchase_invoices WHERE invoice_number LIKE 'ALLOC-%'",
        "DELETE FROM suppliers WHERE code LIKE 'SUP-ALLOC%'",
    ] {
        sqlx::query(statement)
            .execute(&mut *conn)
            .await
            .expect("reset tabel alokasi");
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
async fn alokasi_pembayaran_http() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    for (code, name, account_type) in [
        ("1-1000", "Kas", "Asset"),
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
    let app = purchasing::presentation::routes::router(&state).with_state(state.clone()).layer(axum::middleware::from_fn(|mut req: axum::http::Request<axum::body::Body>, next: axum::middleware::Next| async move {
        req.extensions_mut().insert(shared::middleware::AuthUser { user_id: uuid::Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap(), role: "admin".to_string(), store_id: None });
        next.run(req).await
    }));

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/suppliers",
        Some(json!({ "code": "SUP-ALLOC-1", "name": "PT Alokasi" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let supplier_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-invoices",
        Some(json!({
            "supplier_id": supplier_id,
            "invoice_number": "ALLOC-A",
            "issue_date": "2026-01-05",
            "due_date": "2026-02-05",
            "total_amount": "60.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let invoice_a = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-invoices",
        Some(json!({
            "supplier_id": supplier_id,
            "invoice_number": "ALLOC-B",
            "issue_date": "2026-01-05",
            "due_date": "2026-02-05",
            "total_amount": "40.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let invoice_b = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-invoices/allocate",
        Some(json!({
            "allocations": [
                { "invoice_id": invoice_a, "amount": "20.00" },
                { "invoice_id": invoice_b, "amount": "10.00" }
            ]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let items = response["data"].as_array().expect("array");
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["paid_amount"], "20.00");
    assert_eq!(items[0]["status"], "pending");
    assert_eq!(items[1]["paid_amount"], "10.00");
    assert_eq!(items[1]["status"], "pending");

    // satu jurnal alokasi dengan total 30
    let entries: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entries WHERE reference_number LIKE 'ALLOC-%'",
    )
    .fetch_one(&pool)
    .await
    .expect("hitung jurnal");
    assert_eq!(entries, 1);

    let total_debit: bigdecimal::BigDecimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(jel.debit), 0) FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.journal_entry_id \
         JOIN chart_of_accounts coa ON coa.id = jel.account_id \
         WHERE je.reference_number LIKE 'ALLOC-%' AND coa.code = '2-1000'",
    )
    .fetch_one(&pool)
    .await
    .expect("debit ap");
    assert_eq!(total_debit.to_string(), "30.00");

    // overpayment harus 422
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/purchasing/purchase-invoices/allocate",
        Some(json!({
            "allocations": [
                { "invoice_id": invoice_a, "amount": "50.00" }
            ]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    reset_all(&pool).await;
}
