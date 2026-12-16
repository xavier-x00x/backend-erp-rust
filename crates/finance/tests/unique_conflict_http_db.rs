//! Test HTTP create finance dengan kode duplikat: harus 409, bukan 500.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use finance::presentation::routes::router;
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
        "DELETE FROM journal_entry_lines",
        "DELETE FROM journal_entries",
        "DELETE FROM account_mappings",
        "DELETE FROM chart_of_accounts",
        "DELETE FROM payment_methods",
    ] {
        sqlx::query(statement)
            .execute(&mut *conn)
            .await
            .expect("reset tabel finance");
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

async fn post(app: &Router, uri: &str, body: Value) -> (StatusCode, Value) {
    let req = Request::builder()
        .method("POST")
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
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

fn assert_conflict(status: StatusCode, body: &Value, uri: &str) {
    assert_eq!(status, StatusCode::CONFLICT, "uri: {uri}");
    assert_eq!(body["errors"][0]["code"], "ERR_CONFLICT", "uri: {uri}");
}

#[tokio::test]
#[serial]
async fn kode_duplikat_mengembalikan_409() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let cases = [
        (
            "/api/v1/finance/chart-of-accounts",
            json!({ "code": "1110", "name": "Kas", "account_type": "asset" }),
        ),
        (
            "/api/v1/finance/payment-methods",
            json!({ "code": "CASH", "name": "Tunai" }),
        ),
        (
            "/api/v1/finance/journal-entries",
            json!({ "reference_number": "JE-UNIQ-1", "entry_date": "2026-01-15" }),
        ),
    ];

    for (uri, body) in cases {
        let (status, _) = post(&app, uri, body.clone()).await;
        assert_eq!(status, StatusCode::CREATED, "uri: {uri}");

        let (status, response) = post(&app, uri, body).await;
        assert_conflict(status, &response, uri);
    }
}
