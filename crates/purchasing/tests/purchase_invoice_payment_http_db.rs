//! Test pembayaran penuh tagihan: status, paid_amount, paid_at, jurnal kas,
//! dan rollback bila jurnal gagal.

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
         (SELECT id FROM journal_entries WHERE reference_number LIKE 'PAY-%')",
        "DELETE FROM journal_entries WHERE reference_number LIKE 'PAY-%'",
        "DELETE FROM purchase_invoice_items WHERE purchase_invoice_id IN \
         (SELECT id FROM purchase_invoices WHERE invoice_number LIKE 'PAY-%')",
        "DELETE FROM purchase_invoices WHERE invoice_number LIKE 'PAY-%'",
        "DELETE FROM suppliers WHERE code LIKE 'SUP-PAY%'",
    ] {
        sqlx::query(statement)
            .execute(&mut *conn)
            .await
            .expect("reset tabel pembayaran tagihan");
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
async fn pembayaran_tagihan_http() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    // Akun jurnal dari 0004_seed_core.sql; test lain bisa menghapusnya, jadi pastikan ada.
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
    let app = router(&state).with_state(state.clone()).layer(axum::middleware::from_fn(|mut req: axum::http::Request<axum::body::Body>, next: axum::middleware::Next| async move {
        req.extensions_mut().insert(shared::middleware::AuthUser { user_id: uuid::Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap(), role: "admin".to_string(), store_id: None });
        next.run(req).await
    }));

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/suppliers",
        Some(json!({ "code": "SUP-PAY-1", "name": "PT Sumber" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let supplier_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let create_invoice = |number: &'static str| {
        let app = app.clone();
        let supplier_id = supplier_id.clone();
        async move {
            let (status, response) = send(
                &app,
                "POST",
                "/api/v1/purchasing/purchase-invoices",
                Some(json!({
                    "supplier_id": supplier_id,
                    "invoice_number": number,
                    "issue_date": "2026-01-05",
                    "due_date": "2026-02-05",
                    "total_amount": "150.00"
                })),
            )
            .await;
            assert_eq!(status, StatusCode::CREATED);
            response["data"]["id"].as_str().expect("id ada").to_string()
        }
    };

    let invoice_id = create_invoice("PAY-1").await;

    // pembayaran penuh: status, paid_amount, paid_at
    let (status, response) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/purchase-invoices/{invoice_id}/pay"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["status"], "paid");
    assert_eq!(response["data"]["paid_amount"], "150.00");
    assert!(response["data"]["paid_at"].is_string());

    let entry = sqlx::query_as::<_, (String, bool, Option<time::PrimitiveDateTime>)>(
        "SELECT id, posted, posted_at FROM journal_entries WHERE reference_number = 'PAY-1'",
    )
    .fetch_one(&pool)
    .await
    .expect("jurnal kas harus ada");
    assert!(entry.1);
    assert!(entry.2.is_some());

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
    assert_eq!(lines[0].0, "2-1000");
    assert_eq!(lines[0].1.to_string(), "150.00");
    assert_eq!(lines[0].2, bigdecimal::BigDecimal::from(0));
    assert_eq!(lines[1].0, "1-1000");
    assert_eq!(lines[1].1, bigdecimal::BigDecimal::from(0));
    assert_eq!(lines[1].2.to_string(), "150.00");

    // bayar kedua kali harus 409 dan tidak menambah jurnal
    let (status, response) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/purchase-invoices/{invoice_id}/pay"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(response["errors"][0]["code"], "ERR_CONFLICT");
    let entries: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE reference_number = 'PAY-1'")
            .fetch_one(&pool)
            .await
            .expect("hitung jurnal");
    assert_eq!(entries, 1);

    // id tidak ada harus 404
    let (status, _) = send(
        &app,
        "POST",
        &format!(
            "/api/v1/purchasing/purchase-invoices/{}/pay",
            uuid::Uuid::now_v7()
        ),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // gagal jurnal (referensi bentrok) membatalkan perubahan tagihan
    let invoice_id = create_invoice("PAY-2").await;
    sqlx::query("INSERT INTO journal_entries (id, reference_number, entry_date) VALUES (?, ?, ?)")
        .bind(uuid::Uuid::now_v7().to_string())
        .bind("PAY-2")
        .bind(time::Date::from_calendar_date(2026, time::Month::January, 5).expect("tanggal valid"))
        .execute(&pool)
        .await
        .expect("seed jurnal bentrok harus sukses");

    let (status, _) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/purchase-invoices/{invoice_id}/pay"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let saved = sqlx::query_as::<
        _,
        (
            String,
            bigdecimal::BigDecimal,
            Option<time::PrimitiveDateTime>,
        ),
    >("SELECT status, paid_amount, paid_at FROM purchase_invoices WHERE id = ?")
    .bind(&invoice_id)
    .fetch_one(&pool)
    .await
    .expect("tagihan terbaca");
    assert_eq!(saved.0, "pending");
    assert_eq!(saved.1, bigdecimal::BigDecimal::from(0));
    assert!(saved.2.is_none());

    reset_all(&pool).await;
}
