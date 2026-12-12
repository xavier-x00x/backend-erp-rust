//! Test HTTP `DELETE /api/v1/identity/users/{id}` terhadap `noto_test`.
//!
//! Aturannya sama dengan hapus role dan permission: hapus ulang tetap `204`,
//! dan `404` hanya untuk ID yang tidak pernah ada. Token dibuat untuk user
//! ber-role `admin` agar lolos `PermissionGuard`.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
    middleware as axum_middleware,
};
use identity::{
    domain::user::User,
    infrastructure::repositories::{
        session_repository::SqlxSessionRepository, user_repository::SqlxUserRepository,
    },
    ports::{
        session_repository::{Session, SessionRepository},
        user_repository::UserRepository,
    },
};
use jiff::Timestamp;
use serial_test::serial;
use shared::{
    config::Config, jwt, middleware, password::hash_password, state::AppState, token::hash_token,
};
use sqlx::MySqlPool;
use tower::ServiceExt;
use uuid::Uuid;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";
const SECRET: &str = "rahasia-uji-minimal-32-karakter-ya";

fn config() -> Config {
    Config {
        app_port: 0,
        database_url: TEST_DATABASE_URL.to_string(),
        jwt_secret: SECRET.to_string(),
        jwt_expiry_seconds: 3600,
    }
}

async fn app() -> (Router, AppState) {
    let pool = MySqlPool::connect(TEST_DATABASE_URL)
        .await
        .expect("database noto_test harus bisa diakses");
    let state = AppState::new(pool, config());

    let app = Router::new()
        .merge(identity::router(&state))
        .route_layer(axum_middleware::from_fn_with_state(
            shared::middleware::AuthGuard::new(state.config.clone(), state.pool.clone()),
            middleware::auth,
        ))
        .with_state(state.clone());

    (app, state)
}

/// Membersihkan sisa data test sebelumnya. Hanya baris buatan test ini yang
/// disentuh agar data test modul lain tidak ikut hilang.
async fn bersihkan(pool: &MySqlPool) {
    sqlx::query(
        "DELETE FROM user_sessions WHERE user_id IN \
         (SELECT id FROM users WHERE email LIKE 'uji-hapus-%@contoh.com')",
    )
    .execute(pool)
    .await
    .expect("reset user_sessions sukses");
    sqlx::query("DELETE FROM users WHERE email LIKE 'uji-hapus-%@contoh.com'")
        .execute(pool)
        .await
        .expect("reset users sukses");
}

/// Membuat user admin + sesi aktif, lalu menerbitkan token.
async fn token_admin(state: &AppState) -> String {
    let hash = hash_password("rahasia123").expect("hash password sukses");
    let user = User::new(
        format!("uji-hapus-admin-{}@contoh.com", Uuid::now_v7()),
        hash,
        None,
        Some("admin".to_string()),
    )
    .expect("data user valid");

    SqlxUserRepository::new(state.pool.clone())
        .create(&user)
        .await
        .expect("insert user sukses");

    let token = jwt::issue(user.id, "admin", &state.config.jwt_secret, 60)
        .expect("penerbitan token sukses");

    SqlxSessionRepository::new(state.pool.clone())
        .create(&Session {
            id: Uuid::now_v7(),
            user_id: user.id,
            token_hash: hash_token(&token),
            expires_at: Timestamp::from_second(Timestamp::now().as_second() + 3600)
                .expect("timestamp valid"),
            revoked_at: None,
            created_at: Timestamp::now(),
        })
        .await
        .expect("insert sesi sukses");

    token
}

async fn kirim(
    app: &Router,
    method: &str,
    path: &str,
    token: &str,
    body: Option<serde_json::Value>,
) -> (StatusCode, serde_json::Value) {
    let mut request = Request::builder()
        .method(method)
        .uri(path)
        .header(header::AUTHORIZATION, format!("Bearer {token}"));

    let body = match body {
        Some(json) => {
            request = request.header(header::CONTENT_TYPE, "application/json");
            Body::from(json.to_string())
        }
        None => Body::empty(),
    };

    let response = app
        .clone()
        .oneshot(request.body(body).expect("request valid"))
        .await
        .expect("handler berjalan");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 64 * 1024)
        .await
        .expect("body terbaca");
    let json = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);

    (status, json)
}

#[tokio::test]
#[serial]
async fn hapus_user_ulang_tetap_204_dan_id_tak_dikenal_404() {
    let (app, state) = app().await;
    bersihkan(&state.pool).await;
    let token = token_admin(&state).await;

    let (status, body) = kirim(
        &app,
        "POST",
        "/api/v1/identity/users",
        &token,
        Some(serde_json::json!({
            "email": format!("uji-hapus-{}@contoh.com", Uuid::now_v7()),
            "password": "rahasia123",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body: {body}");
    let id = body["data"]["id"].as_str().expect("id ada").to_string();

    let (status, _) = kirim(
        &app,
        "DELETE",
        &format!("/api/v1/identity/users/{id}"),
        &token,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // Hapus ulang idempoten: user sudah nonaktif, tetapi tetap 204.
    let (status, _) = kirim(
        &app,
        "DELETE",
        &format!("/api/v1/identity/users/{id}"),
        &token,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let aktif: bool = sqlx::query_scalar("SELECT is_active FROM users WHERE id = ?")
        .bind(&id)
        .fetch_one(&state.pool)
        .await
        .expect("select user sukses");
    assert!(!aktif, "user harus tetap nonaktif");

    // ID yang tidak pernah ada tetap 404.
    let (status, _) = kirim(
        &app,
        "DELETE",
        &format!("/api/v1/identity/users/{}", Uuid::now_v7()),
        &token,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
