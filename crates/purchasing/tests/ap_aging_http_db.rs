//! Test aging hutang: bucket per umur berdasarkan due_date, tagihan lunas dikecualikan.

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
         (SELECT id FROM journal_entries WHERE reference_number LIKE 'AGE-%')",
        "DELETE FROM journal_entries WHERE reference_number LIKE 'AGE-%'",
        "DELETE FROM purchase_invoice_items WHERE purchase_invoice_id IN \
         (SELECT id FROM purchase_invoices WHERE invoice_number LIKE 'AGE-%')",
        "DELETE FROM purchase_invoices WHERE invoice_number LIKE 'AGE-%'",
        "DELETE FROM suppliers WHERE code LIKE 'SUP-AGE%'",
    ] {
        sqlx::query(statement)
            .execute(&mut *conn)
            .await
            .expect("reset tabel aging");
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
async fn aging_hutang_http() {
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
    let app = router(&state).with_state(state.clone()).layer(axum::middleware::from_fn(|mut req: axum::http::Request<axum::body::Body>, next: axum::middleware::Next| async move {
        req.extensions_mut().insert(shared::middleware::AuthUser { user_id: uuid::Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap(), role: "admin".to_string(), store_id: None });
        next.run(req).await
    }));

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/suppliers",
        Some(json!({ "code": "SUP-AGE-1", "name": "PT Aging" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let supplier_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let make_invoice = |app: Router,
                        supplier_id: String,
                        number: &'static str,
                        due: &'static str,
                        total: &'static str| async move {
        let (status, response) = send(
            &app,
            "POST",
            "/api/v1/purchasing/purchase-invoices",
            Some(json!({
                "supplier_id": supplier_id,
                "invoice_number": number,
                "issue_date": "2026-01-01",
                "due_date": due,
                "total_amount": total
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        response["data"]["id"].as_str().expect("id ada").to_string()
    };

    // tagihan lunas harus dikecualikan
    let paid_id = make_invoice(
        app.clone(),
        supplier_id.clone(),
        "AGE-PAID",
        "2026-01-20",
        "500.00",
    )
    .await;
    let (status, _) = send(
        &app,
        "POST",
        &format!("/api/v1/purchasing/purchase-invoices/{paid_id}/pay"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    make_invoice(
        app.clone(),
        supplier_id.clone(),
        "AGE-CUR",
        "2026-02-10",
        "100.00",
    )
    .await;
    make_invoice(
        app.clone(),
        supplier_id.clone(),
        "AGE-30",
        "2026-01-25",
        "200.00",
    )
    .await;
    make_invoice(
        app.clone(),
        supplier_id.clone(),
        "AGE-60",
        "2025-12-20",
        "300.00",
    )
    .await;
    make_invoice(
        app.clone(),
        supplier_id.clone(),
        "AGE-90",
        "2025-11-10",
        "350.00",
    )
    .await;
    make_invoice(app.clone(), supplier_id, "AGE-OLD", "2025-10-01", "400.00").await;

    let (status, response) = send(
        &app,
        "GET",
        "/api/v1/purchasing/purchase-invoices/aging?as_of=2026-02-01",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["as_of"], "2026-02-01");

    let buckets = response["data"]["buckets"]
        .as_array()
        .expect("buckets array");
    assert_eq!(buckets.len(), 5);

    let find = |name: &str| {
        buckets.iter().find(|b| b["bucket"] == name).unwrap()["total_amount"]
            .as_str()
            .unwrap()
            .to_string()
    };

    assert_eq!(find("current"), "100.00");
    assert_eq!(find("1-30"), "200.00");
    assert_eq!(find("31-60"), "300.00");
    assert_eq!(find("61-90"), "350.00");
    assert_eq!(find("90+"), "400.00");

    // tanggal tidak valid harus 422
    let (status, _) = send(
        &app,
        "GET",
        "/api/v1/purchasing/purchase-invoices/aging?as_of=not-a-date",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    reset_all(&pool).await;
}
