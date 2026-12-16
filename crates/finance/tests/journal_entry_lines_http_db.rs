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
    MySqlPool::connect(TEST_DATABASE_URL).await.expect("db")
}
async fn reset_all(pool: &MySqlPool) {
    for stmt in [
        "DELETE FROM journal_entry_lines",
        "DELETE FROM journal_entries",
        "DELETE FROM account_mappings",
        "DELETE FROM chart_of_accounts",
    ] {
        sqlx::query(stmt).execute(pool).await.expect("reset");
    }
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
fn amount(value: &Value) -> f64 {
    value
        .as_str()
        .map(|v| v.parse().expect("angka"))
        .unwrap_or_else(|| value.as_f64().expect("angka"))
}
async fn send(app: &Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    let req = match body {
        Some(body) => builder
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap(),
        None => {
            builder = builder.header("accept", "application/json");
            builder.body(Body::empty()).unwrap()
        }
    };
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
#[serial]
async fn journal_entry_line_crud() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let (status, account) = send(
        &app,
        "POST",
        "/api/v1/finance/chart-of-accounts",
        Some(json!({
            "code": "1110",
            "name": "Kas",
            "account_type": "asset"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let account_id = account["data"]["id"].as_str().unwrap().to_string();

    let (status, entry) = send(
        &app,
        "POST",
        "/api/v1/finance/journal-entries",
        Some(json!({
            "reference_number": "JE/2026/01/0001",
            "entry_date": "2026-01-15"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let journal_entry_id = entry["data"]["id"].as_str().unwrap().to_string();

    let (status, line) = send(
        &app,
        "POST",
        "/api/v1/finance/journal-entry-lines",
        Some(json!({
            "journal_entry_id": journal_entry_id,
            "account_id": account_id,
            "debit": "100.00",
            "credit": "0.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert!(line["data"]["id"].as_str().is_some());
    assert_eq!(line["data"]["journal_entry_id"], journal_entry_id);
    assert_eq!(line["data"]["line_order"], 0);
    assert!((amount(&line["data"]["debit"]) - 100.0).abs() < 1e-9);
    assert!((amount(&line["data"]["credit"]) - 0.0).abs() < 1e-9);

    let uri = format!(
        "/api/v1/finance/journal-entry-lines/{}",
        line["data"]["id"].as_str().unwrap()
    );
    let (status, fetched) = send(&app, "GET", &uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert!((amount(&fetched["data"]["debit"]) - 100.0).abs() < 1e-9);

    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/finance/journal-entry-lines",
        Some(json!({
            "journal_entry_id": journal_entry_id,
            "account_id": account_id,
            "debit": "0.00",
            "credit": "0.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, body) = send(
        &app,
        "POST",
        "/api/v1/finance/journal-entry-lines",
        Some(json!({
            "journal_entry_id": uuid::Uuid::now_v7().to_string(),
            "account_id": account_id,
            "debit": "10.00",
            "credit": "0.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["errors"][0]["code"], "ERR_VALIDATION");
}

#[tokio::test]
#[serial]
async fn posted_journal_entry_rejects_new_line() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let (status, account) = send(
        &app,
        "POST",
        "/api/v1/finance/chart-of-accounts",
        Some(json!({
            "code": "1110",
            "name": "Kas",
            "account_type": "asset"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let account_id = account["data"]["id"].as_str().unwrap().to_string();

    let (status, entry) = send(
        &app,
        "POST",
        "/api/v1/finance/journal-entries",
        Some(json!({
            "reference_number": "JE/POSTED/1",
            "entry_date": "2026-01-15"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let journal_entry_id = entry["data"]["id"].as_str().unwrap().to_string();

    sqlx::query("UPDATE journal_entries SET posted = TRUE, posted_at = NOW() WHERE id = ?")
        .bind(&journal_entry_id)
        .execute(&pool)
        .await
        .expect("mark posted");

    let (status, body) = send(
        &app,
        "POST",
        "/api/v1/finance/journal-entry-lines",
        Some(json!({
            "journal_entry_id": journal_entry_id,
            "account_id": account_id,
            "debit": "10.00",
            "credit": "0.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["errors"][0]["code"], "ERR_CONFLICT");
}
