//! Test HTTP supplier: create, list, get, update, nonaktif, dan kode duplikat
//! (409) pada MySQL lokal `noto_test`.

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
    for statement in ["DELETE FROM product_suppliers", "DELETE FROM suppliers"] {
        sqlx::query(statement)
            .execute(&mut *conn)
            .await
            .expect("reset tabel purchasing");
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
async fn supplier_create_list_get_dan_kode_duplikat() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router(&state).with_state(state.clone()).layer(axum::middleware::from_fn(|mut req: axum::http::Request<axum::body::Body>, next: axum::middleware::Next| async move {
        req.extensions_mut().insert(shared::middleware::AuthUser { user_id: uuid::Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap(), role: "admin".to_string(), store_id: None });
        next.run(req).await
    }));

    // create
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/suppliers",
        Some(json!({
            "code": "  SUP-1  ",
            "name": "  PT Sumber Pangan  ",
            "contact_person": "Budi",
            "email": "budi@sumber.test",
            "phone": "021-555",
            "address": "Jl. Pasar 1"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(response["data"]["code"], "SUP-1");
    assert_eq!(response["data"]["name"], "PT Sumber Pangan");
    assert_eq!(response["data"]["is_active"], true);
    let id = response["data"]["id"].as_str().expect("id ada").to_string();

    // kode duplikat harus 409, bukan 500
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/suppliers",
        Some(json!({ "code": "SUP-1", "name": "PT Lain" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(response["errors"][0]["code"], "ERR_CONFLICT");

    // list
    let (status, response) = send(&app, "GET", "/api/v1/purchasing/suppliers", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"].as_array().expect("array").len(), 1);
    assert_eq!(response["data"][0]["code"], "SUP-1");

    // get
    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/purchasing/suppliers/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["id"], id);
    assert_eq!(response["data"]["email"], "budi@sumber.test");

    // get id yang tidak ada harus 404
    let (status, _) = send(
        &app,
        "GET",
        &format!("/api/v1/purchasing/suppliers/{}", uuid::Uuid::now_v7()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
#[serial]
async fn supplier_update_dan_nonaktif() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router(&state).with_state(state.clone()).layer(axum::middleware::from_fn(|mut req: axum::http::Request<axum::body::Body>, next: axum::middleware::Next| async move {
        req.extensions_mut().insert(shared::middleware::AuthUser { user_id: uuid::Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap(), role: "admin".to_string(), store_id: None });
        next.run(req).await
    }));

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/purchasing/suppliers",
        Some(json!({ "code": "SUP-2", "name": "PT Awal" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = response["data"]["id"].as_str().expect("id ada").to_string();

    // isi dulu semua field opsional
    let (status, _) = send(
        &app,
        "PUT",
        &format!("/api/v1/purchasing/suppliers/{id}"),
        Some(json!({
            "email": "awal@supplier.test",
            "phone": "021-111",
            "address": "Jl. Awal 1",
            "contact_person": "Budi"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // update: nama berubah, field yang tidak dikirim memakai nilai lama
    let (status, response) = send(
        &app,
        "PUT",
        &format!("/api/v1/purchasing/suppliers/{id}"),
        Some(json!({ "name": "  PT Baru  " })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["name"], "PT Baru");
    assert_eq!(response["data"]["code"], "SUP-2");
    assert_eq!(response["data"]["email"], "awal@supplier.test");
    assert_eq!(response["data"]["phone"], "021-111");
    assert_eq!(response["data"]["address"], "Jl. Awal 1");
    assert_eq!(response["data"]["contact_person"], "Budi");
    assert_eq!(response["data"]["is_active"], true);

    // kirim null berarti kosongkan
    let (status, response) = send(
        &app,
        "PUT",
        &format!("/api/v1/purchasing/suppliers/{id}"),
        Some(json!({ "email": null, "phone": "021-999" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["email"], Value::Null);
    assert_eq!(response["data"]["phone"], "021-999");
    assert_eq!(response["data"]["address"], "Jl. Awal 1");

    // update id yang tidak ada harus 404
    let (status, _) = send(
        &app,
        "PUT",
        &format!("/api/v1/purchasing/suppliers/{}", uuid::Uuid::now_v7()),
        Some(json!({ "code": "SUP-X", "name": "PT X", "is_active": true })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // nonaktif
    let (status, _) = send(
        &app,
        "DELETE",
        &format!("/api/v1/purchasing/suppliers/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/purchasing/suppliers/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["is_active"], false);

    // nonaktif id yang tidak ada harus 404
    let (status, _) = send(
        &app,
        "DELETE",
        &format!("/api/v1/purchasing/suppliers/{}", uuid::Uuid::now_v7()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
