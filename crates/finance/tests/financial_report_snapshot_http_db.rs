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
    sqlx::query("DELETE FROM financial_report_snapshots")
        .execute(pool)
        .await
        .expect("reset frs");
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
            .body(Body::from(body.to_string()))
            .unwrap(),
        None => builder.body(Body::empty()).unwrap(),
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
async fn financial_report_snapshot_crud() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let (status, snapshot) = send(
        &app,
        "POST",
        "/api/v1/finance/financial-report-snapshots",
        Some(json!({
            "report_type": "balance_sheet",
            "period_start": "2026-01-01",
            "period_end": "2026-01-31",
            "data": { "total_assets": 1500, "total_liabilities": 500 }
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert!(snapshot["data"]["id"].as_str().is_some());
    assert_eq!(snapshot["data"]["report_type"], "balance_sheet");
    assert_eq!(snapshot["data"]["period_start"], "2026-01-01");
    assert_eq!(snapshot["data"]["period_end"], "2026-01-31");
    assert_eq!(snapshot["data"]["data"]["total_assets"], 1500);

    let uri = format!(
        "/api/v1/finance/financial-report-snapshots/{}",
        snapshot["data"]["id"].as_str().unwrap()
    );
    let (status, fetched) = send(&app, "GET", &uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(fetched["data"]["data"]["total_assets"], 1500);

    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/finance/financial-report-snapshots",
        Some(json!({
            "report_type": "pnl",
            "period_start": "2026-02-01",
            "period_end": "2026-01-01",
            "data": {}
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, body) = send(
        &app,
        "POST",
        "/api/v1/finance/financial-report-snapshots",
        Some(json!({
            "report_type": "balance_sheet",
            "period_start": "2026-01-01",
            "period_end": "2026-01-31",
            "generated_by": uuid::Uuid::now_v7().to_string(),
            "data": {}
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["errors"][0]["code"], "ERR_VALIDATION");
}
