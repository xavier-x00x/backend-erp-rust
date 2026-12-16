use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use sales::presentation::routes::router;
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
    sqlx::query("SET FOREIGN_KEY_CHECKS = 0")
        .execute(&mut *conn)
        .await
        .expect("matikan fk");
    sqlx::query("DELETE FROM pos_registers")
        .execute(&mut *conn)
        .await
        .expect("reset pos_registers");
    sqlx::query("SET FOREIGN_KEY_CHECKS = 1")
        .execute(&mut *conn)
        .await
        .expect("nyalakan fk");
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
async fn pos_register_crud() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-registers",
        Some(json!({
            "name": "  Kasir 1  ",
            "code": "  POS-01  ",
            "starting_cash": "150000.50"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(response["data"]["name"], "Kasir 1");
    assert_eq!(response["data"]["code"], "POS-01");
    assert_eq!(response["data"]["status"], "active");
    assert_eq!(response["data"]["starting_cash"], "150000.50");
    let id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-registers",
        Some(json!({ "name": "Kasir 2", "code": "POS-02" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(response["data"]["starting_cash"], "0");

    let (status, response) = send(&app, "GET", "/api/v1/sales/pos-registers", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"].as_array().expect("array").len(), 2);

    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/sales/pos-registers/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["code"], "POS-01");

    let (status, _) = send(
        &app,
        "GET",
        &format!("/api/v1/sales/pos-registers/{}", uuid::Uuid::now_v7()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
#[serial]
async fn pos_register_menolak_duplikat_dan_input_tidak_valid() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-registers",
        Some(json!({ "name": "Kasir 1", "code": "POS-01" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-registers",
        Some(json!({ "name": "Kasir 2", "code": "POS-01" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(response["errors"][0]["code"], "ERR_CONFLICT");

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-registers",
        Some(json!({ "name": "Kasir 3", "code": "POS-03", "starting_cash": "-1" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-registers",
        Some(json!({ "name": "Kasir 4", "code": "POS-04", "starting_cash": "banyak" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");
}

#[tokio::test]
#[serial]
async fn pos_register_update_dan_nonaktif() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-registers",
        Some(json!({ "name": "Kasir 1", "code": "POS-01", "starting_cash": "100000" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, response) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/pos-registers/{id}"),
        Some(json!({
            "name": "  Kasir Utama  ",
            "code": "POS-01",
            "starting_cash": "200000.75",
            "status": "active"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["name"], "Kasir Utama");
    assert_eq!(response["data"]["starting_cash"], "200000.75");

    let (status, response) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/pos-registers/{id}"),
        Some(json!({
            "name": "Kasir Utama",
            "code": "POS-01",
            "starting_cash": "200000.75",
            "status": "tutup"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    let (status, _) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/pos-registers/{}", uuid::Uuid::now_v7()),
        Some(json!({
            "name": "Tidak Ada",
            "code": "POS-99",
            "starting_cash": "0",
            "status": "active"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send(
        &app,
        "DELETE",
        &format!("/api/v1/sales/pos-registers/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/sales/pos-registers/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["status"], "inactive");

    let (status, _) = send(
        &app,
        "DELETE",
        &format!("/api/v1/sales/pos-registers/{}", uuid::Uuid::now_v7()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
