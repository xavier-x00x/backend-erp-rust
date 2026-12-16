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
use uuid::Uuid;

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
    sqlx::query("DELETE FROM pos_sessions")
        .execute(&mut *conn)
        .await
        .expect("reset pos_sessions");
    sqlx::query("DELETE FROM pos_registers")
        .execute(&mut *conn)
        .await
        .expect("reset pos_registers");
    sqlx::query("DELETE FROM users WHERE email LIKE 'uji-%'")
        .execute(&mut *conn)
        .await
        .expect("reset user uji");
    sqlx::query("SET FOREIGN_KEY_CHECKS = 1")
        .execute(&mut *conn)
        .await
        .expect("nyalakan fk");
}

async fn seed_register(pool: &MySqlPool, status: &str) -> Uuid {
    seed_register_with_code(pool, status, "POS-UJI").await
}

async fn seed_register_with_code(pool: &MySqlPool, status: &str, code: &str) -> Uuid {
    let warehouse_id = Uuid::now_v7();
    sqlx::query("INSERT INTO warehouses (id, name, code) VALUES (?, 'Gudang Uji', ?)")
        .bind(warehouse_id.to_string())
        .bind(format!("WH-{}", warehouse_id))
        .execute(pool)
        .await
        .expect("seed gudang");

    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO pos_registers (id, name, code, status, starting_cash, warehouse_id) \
         VALUES (?, 'Kasir Uji', ?, ?, 0, ?)",
    )
    .bind(id.to_string())
    .bind(code)
    .bind(status)
    .bind(warehouse_id.to_string())
    .execute(pool)
    .await
    .expect("seed register");

    id
}

async fn seed_user(pool: &MySqlPool) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO users (id, email, password_hash, full_name, is_active, role) \
         VALUES (?, ?, 'hash-uji', 'Kasir Uji', TRUE, 'admin')",
    )
    .bind(id.to_string())
    .bind(format!("uji-{id}@contoh.id"))
    .execute(pool)
    .await
    .expect("seed user");

    id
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
async fn open_session_berhasil() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let register_id = seed_register(&pool, "active").await;
    let user_id = seed_user(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-sessions",
        Some(json!({
            "pos_register_id": register_id,
            "user_id": user_id,
            "start_cash": "100000.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(response["data"]["pos_register_id"], register_id.to_string());
    assert_eq!(response["data"]["status"], "open");
    assert_eq!(response["data"]["start_cash"], "100000.00");
    assert_eq!(response["data"]["expected_cash"], "100000.00");
    assert_eq!(response["data"]["end_cash"], Value::Null);
    assert_eq!(response["data"]["cash_difference"], Value::Null);
    let id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/sales/pos-sessions/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["id"], id);

    let (status, response) = send(&app, "GET", "/api/v1/sales/pos-sessions", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"].as_array().expect("array").len(), 1);

    let (status, _) = send(
        &app,
        "GET",
        &format!("/api/v1/sales/pos-sessions/{}", Uuid::now_v7()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
#[serial]
async fn open_session_menolak_duplikat_dan_input_tidak_valid() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let register_id = seed_register(&pool, "active").await;
    let user_id = seed_user(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let body = json!({
        "pos_register_id": register_id,
        "user_id": user_id,
        "start_cash": "0"
    });
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-sessions",
        Some(body.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-sessions",
        Some(body.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(response["errors"][0]["code"], "ERR_CONFLICT");

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-sessions",
        Some(json!({
            "pos_register_id": Uuid::now_v7(),
            "user_id": user_id,
            "start_cash": "0"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(response["errors"][0]["code"], "ERR_NOT_FOUND");

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-sessions",
        Some(json!({
            "pos_register_id": register_id,
            "user_id": user_id,
            "start_cash": "-1"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");
}

#[tokio::test]
#[serial]
async fn close_session_menghitung_selisih() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let register_id = seed_register(&pool, "active").await;
    let second_register_id = seed_register_with_code(&pool, "active", "POS-UJI-2").await;
    let user_id = seed_user(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-sessions",
        Some(json!({
            "pos_register_id": register_id,
            "user_id": user_id,
            "start_cash": "100000.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, response) = send(
        &app,
        "POST",
        &format!("/api/v1/sales/pos-sessions/{id}/close"),
        Some(json!({ "actual_cash": "105000.50" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["status"], "closed");
    assert_eq!(response["data"]["end_cash"], "105000.50");
    assert_eq!(response["data"]["cash_difference"], "5000.50");
    assert!(response["data"]["end_time"].as_str().is_some());

    let (status, response) = send(
        &app,
        "POST",
        &format!("/api/v1/sales/pos-sessions/{id}/close"),
        Some(json!({ "actual_cash": "105000.50" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(response["errors"][0]["code"], "ERR_CONFLICT");

    let (status, _) = send(
        &app,
        "POST",
        &format!("/api/v1/sales/pos-sessions/{}/close", Uuid::now_v7()),
        Some(json!({ "actual_cash": "0" })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-sessions",
        Some(json!({
            "pos_register_id": second_register_id,
            "user_id": user_id,
            "start_cash": "50000.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let second_id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, response) = send(
        &app,
        "POST",
        &format!("/api/v1/sales/pos-sessions/{second_id}/close"),
        Some(json!({ "actual_cash": "-1" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    let (status, response) = send(
        &app,
        "POST",
        &format!("/api/v1/sales/pos-sessions/{second_id}/close"),
        Some(json!({ "actual_cash": "45000.00" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["cash_difference"], "-5000.00");
}

#[tokio::test]
#[serial]
async fn open_session_bersamaan_hanya_satu_yang_sukses() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let register_id = seed_register(&pool, "active").await;
    let user_id = seed_user(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let body = json!({
        "pos_register_id": register_id,
        "user_id": user_id,
        "start_cash": "10000.00"
    });

    let first = send(
        &app,
        "POST",
        "/api/v1/sales/pos-sessions",
        Some(body.clone()),
    );
    let second = send(
        &app,
        "POST",
        "/api/v1/sales/pos-sessions",
        Some(body.clone()),
    );
    let ((first_status, _), (second_status, _)) = tokio::join!(first, second);

    let mut statuses = [first_status, second_status];
    statuses.sort();
    assert_eq!(
        statuses,
        [StatusCode::CREATED, StatusCode::CONFLICT],
        "hanya satu request boleh membuat sesi"
    );

    let (status, response) = send(&app, "GET", "/api/v1/sales/pos-sessions", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"].as_array().expect("array").len(), 1);
}

#[tokio::test]
#[serial]
async fn close_session_bersamaan_hanya_satu_yang_sukses() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let register_id = seed_register(&pool, "active").await;
    let user_id = seed_user(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-sessions",
        Some(json!({
            "pos_register_id": register_id,
            "user_id": user_id,
            "start_cash": "10000.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = response["data"]["id"].as_str().expect("id ada").to_string();

    let uri = format!("/api/v1/sales/pos-sessions/{id}/close");
    let body = json!({ "actual_cash": "12000.00" });
    let first = send(&app, "POST", &uri, Some(body.clone()));
    let second = send(&app, "POST", &uri, Some(body.clone()));
    let ((first_status, _), (second_status, _)) = tokio::join!(first, second);

    let mut statuses = [first_status, second_status];
    statuses.sort();
    assert_eq!(
        statuses,
        [StatusCode::OK, StatusCode::CONFLICT],
        "hanya satu request boleh menutup sesi"
    );

    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/sales/pos-sessions/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["status"], "closed");
    assert_eq!(response["data"]["cash_difference"], "2000.00");
}

#[tokio::test]
#[serial]
async fn open_session_menolak_register_nonaktif() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let register_id = seed_register(&pool, "inactive").await;
    let user_id = seed_user(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/pos-sessions",
        Some(json!({
            "pos_register_id": register_id,
            "user_id": user_id,
            "start_cash": "0"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");
}
