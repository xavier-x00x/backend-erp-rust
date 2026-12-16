use axum::{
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
async fn send(
    app: &axum::Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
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
        smtp: None,
    }
}

#[tokio::test]
#[serial]
async fn chart_of_account_crud() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/finance/chart-of-accounts")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "code": "1110",
                "name": "Kas",
                "account_type": "asset"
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
    assert_eq!(json["data"]["account_type"], "ASSET");
    assert_eq!(json["data"]["is_active"], true);
    let req = Request::builder()
        .method("GET")
        .uri(format!(
            "/api/v1/finance/chart-of-accounts/{}",
            json["data"]["id"].as_str().unwrap()
        ))
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/finance/chart-of-accounts")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "code": "1120",
                "name": "Bank",
                "account_type": "asset",
                "parent_id": uuid::Uuid::now_v7().to_string()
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

#[tokio::test]
#[serial]
async fn chart_of_account_update_dan_nonaktif() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/finance/chart-of-accounts",
        Some(json!({
            "code": "1210",
            "name": "Piutang",
            "account_type": "asset"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, response) = send(
        &app,
        "PUT",
        &format!("/api/v1/finance/chart-of-accounts/{id}"),
        Some(json!({
            "code": " 1211 ",
            "name": "  Piutang Usaha  ",
            "account_type": "liability",
            "is_active": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["code"], "1211");
    assert_eq!(response["data"]["name"], "Piutang Usaha");
    assert_eq!(response["data"]["account_type"], "LIABILITY");

    // tipe akun salah harus 422
    let (status, response) = send(
        &app,
        "PUT",
        &format!("/api/v1/finance/chart-of-accounts/{id}"),
        Some(json!({
            "code": "1211",
            "name": "Piutang Usaha",
            "account_type": "salah",
            "is_active": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    // update id yang tidak ada harus 404
    let (status, _) = send(
        &app,
        "PUT",
        &format!("/api/v1/finance/chart-of-accounts/{}", uuid::Uuid::now_v7()),
        Some(json!({
            "code": "1212",
            "name": "Piutang Lain",
            "account_type": "asset",
            "is_active": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send(
        &app,
        "DELETE",
        &format!("/api/v1/finance/chart-of-accounts/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/finance/chart-of-accounts/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["is_active"], false);

    let (status, _) = send(
        &app,
        "DELETE",
        &format!("/api/v1/finance/chart-of-accounts/{}", uuid::Uuid::now_v7()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
