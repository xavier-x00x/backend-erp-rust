use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use finance::presentation::routes::router;
use serde_json::json;
use serial_test::serial;
use shared::{config::Config, state::AppState};
use sqlx::MySqlPool;
use tower::ServiceExt;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL).await.expect("db")
}
async fn reset_all(pool: &MySqlPool) {
    sqlx::query("DELETE FROM journal_entries")
        .execute(pool)
        .await
        .expect("reset je");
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
async fn journal_entry_crud() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/finance/journal-entries")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "reference_number": "JE/2026/01/0001",
                "description": "Jurnal umum",
                "entry_date": "2026-01-15",
                "notes": "catatan"
            })
            .to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(json["data"]["id"].as_str().is_some());
    assert_eq!(json["data"]["reference_number"], "JE/2026/01/0001");
    assert_eq!(json["data"]["posted"], false);
    assert_eq!(json["data"]["entry_date"], "2026-01-15");

    let req = Request::builder()
        .method("GET")
        .uri(format!(
            "/api/v1/finance/journal-entries/{}",
            json["data"]["id"].as_str().unwrap()
        ))
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/finance/journal-entries")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "reference_number": "JE/2026/01/0002",
                "entry_date": "2026-01-16",
                "created_by": uuid::Uuid::now_v7().to_string()
            })
            .to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["errors"][0]["code"], "ERR_VALIDATION");
}
