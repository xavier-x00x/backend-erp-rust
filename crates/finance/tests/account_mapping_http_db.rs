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
    let mut conn = pool.acquire().await.expect("conn");
    sqlx::query("DELETE FROM journal_entry_lines")
        .execute(&mut *conn)
        .await
        .expect("reset jel");
    sqlx::query("DELETE FROM journal_entries")
        .execute(&mut *conn)
        .await
        .expect("reset je");
    sqlx::query("DELETE FROM account_mappings")
        .execute(&mut *conn)
        .await
        .expect("reset am");
    sqlx::query("DELETE FROM chart_of_accounts")
        .execute(&mut *conn)
        .await
        .expect("reset coa");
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
async fn account_mapping_crud() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    // create two accounts
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/finance/chart-of-accounts")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"code":"1110","name":"Kas","account_type":"asset"}).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let from: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let from_id = from["data"]["id"].as_str().unwrap();

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/finance/chart-of-accounts")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"code":"1120","name":"Bank","account_type":"asset"}).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let to: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let to_id = to["data"]["id"].as_str().unwrap();

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/finance/account-mappings")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "from_account_id": from_id,
                "to_account_id": to_id,
                "description": "map kas ke bank"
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
    assert_eq!(json["data"]["is_active"], true);

    let req = Request::builder()
        .method("GET")
        .uri(format!(
            "/api/v1/finance/account-mappings/{}",
            json["data"]["id"].as_str().unwrap()
        ))
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/finance/account-mappings")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "from_account_id": uuid::Uuid::now_v7().to_string(),
                "to_account_id": to_id,
                "description": "akun asal tidak ada"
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
