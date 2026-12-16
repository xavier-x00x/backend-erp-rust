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
    sqlx::query("DELETE FROM payment_methods")
        .execute(&mut *conn)
        .await
        .expect("reset pm");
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
async fn payment_method_crud() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/finance/payment-methods")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "code": "CASH",
                "name": "Tunai",
                "description": "Pembayaran tunai"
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
    assert_eq!(json["data"]["code"], "CASH");
    assert_eq!(json["data"]["is_active"], true);
    let req = Request::builder()
        .method("GET")
        .uri(format!(
            "/api/v1/finance/payment-methods/{}",
            json["data"]["id"].as_str().unwrap()
        ))
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
#[serial]
async fn payment_method_update_dan_nonaktif() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/finance/payment-methods",
        Some(json!({ "code": "TRF", "name": "Transfer" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, response) = send(
        &app,
        "PUT",
        &format!("/api/v1/finance/payment-methods/{id}"),
        Some(json!({
            "code": " TRF ",
            "name": "  Transfer Bank  ",
            "description": "  Via bank  ",
            "is_active": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["code"], "TRF");
    assert_eq!(response["data"]["name"], "Transfer Bank");
    assert_eq!(response["data"]["description"], "Via bank");

    // update id yang tidak ada harus 404
    let (status, _) = send(
        &app,
        "PUT",
        &format!("/api/v1/finance/payment-methods/{}", uuid::Uuid::now_v7()),
        Some(json!({ "code": "TRF2", "name": "Lain", "is_active": true })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send(
        &app,
        "DELETE",
        &format!("/api/v1/finance/payment-methods/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/finance/payment-methods/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["is_active"], false);

    let (status, _) = send(
        &app,
        "DELETE",
        &format!("/api/v1/finance/payment-methods/{}", uuid::Uuid::now_v7()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
