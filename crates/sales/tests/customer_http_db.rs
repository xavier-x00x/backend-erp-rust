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
    sqlx::query("DELETE FROM customers")
        .execute(&mut *conn)
        .await
        .expect("reset customers");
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
async fn customer_crud_dan_pencarian() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/customers",
        Some(json!({
            "code": "  CUST-001  ",
            "name": "  Budi  ",
            "email": "  budi@contoh.id  ",
            "phone": " 0812 ",
            "address": "  Jalan Mawar 1  ",
            "tax_id": null
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(response["data"]["code"], "CUST-001");
    assert_eq!(response["data"]["name"], "Budi");
    assert_eq!(response["data"]["email"], "budi@contoh.id");
    assert_eq!(response["data"]["address"], "Jalan Mawar 1");
    assert_eq!(response["data"]["is_active"], true);
    let id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/sales/customers",
        Some(json!({ "code": "CUST-002", "name": "Ani" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, response) = send(&app, "GET", "/api/v1/sales/customers", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"].as_array().expect("array").len(), 2);

    let (status, response) = send(&app, "GET", "/api/v1/sales/customers?search=Budi", None).await;
    assert_eq!(status, StatusCode::OK);
    let rows = response["data"].as_array().expect("array");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["id"], id);

    let (status, _) = send(
        &app,
        "GET",
        &format!("/api/v1/sales/customers/{}", uuid::Uuid::now_v7()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
#[serial]
async fn customer_menolak_duplikat_dan_input_tidak_valid() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/sales/customers",
        Some(json!({ "code": "CUST-001", "name": "Budi" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/customers",
        Some(json!({ "code": "CUST-001", "name": "Ani" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(response["errors"][0]["code"], "ERR_CONFLICT");

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/customers",
        Some(json!({ "code": "CUST-003", "name": "   " })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/customers",
        Some(json!({ "code": "CUST-004", "name": "Citra", "email": "citra.contoh.id" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");
}

#[tokio::test]
#[serial]
async fn customer_update_dan_nonaktif() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/customers",
        Some(json!({ "code": "CUST-001", "name": "Budi" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, response) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/customers/{id}"),
        Some(json!({
            "code": " CUST-001 ",
            "name": "  Budi Santoso  ",
            "phone": " 0812 ",
            "is_active": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["name"], "Budi Santoso");
    assert_eq!(response["data"]["phone"], "0812");

    let (status, _) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/customers/{}", uuid::Uuid::now_v7()),
        Some(json!({ "code": "CUST-999", "name": "Tidak Ada", "is_active": true })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send(
        &app,
        "DELETE",
        &format!("/api/v1/sales/customers/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, response) =
        send(&app, "GET", &format!("/api/v1/sales/customers/{id}"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["is_active"], false);

    let (status, _) = send(
        &app,
        "DELETE",
        &format!("/api/v1/sales/customers/{}", uuid::Uuid::now_v7()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
#[serial]
async fn hapus_customer_dua_kali_tetap_204_dan_id_asing_404() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/customers",
        Some(json!({ "code": "CUST-001", "name": "Budi" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = response["data"]["id"].as_str().expect("id ada").to_string();

    for _ in 0..2 {
        let (status, _) = send(
            &app,
            "DELETE",
            &format!("/api/v1/sales/customers/{id}"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }

    let (status, response) =
        send(&app, "GET", &format!("/api/v1/sales/customers/{id}"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["is_active"], false);

    let (status, _) = send(
        &app,
        "DELETE",
        &format!("/api/v1/sales/customers/{}", uuid::Uuid::now_v7()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
