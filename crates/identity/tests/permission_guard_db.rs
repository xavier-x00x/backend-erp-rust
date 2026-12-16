//! Test middleware permission: role tanpa `role_permissions` harus 403.
//!
//! Memakai `noto_test`; role `kernel` sengaja tidak ada di tabel `roles`
//! sehingga `PermissionChecker` selalu menjawab `false`.
//!
//! Middleware auth sekarang juga memeriksa `user_sessions`, jadi setiap token di
//! sini dibuat lewat helper `terbit_token` yang ikut menyimpan sesi aktif.

use std::sync::Arc;

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
    middleware as axum_middleware,
    routing::get,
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
    config::Config,
    jwt,
    middleware::{self, AuthGuard, PermissionGuard},
    password::hash_password,
    state::AppState,
    token::hash_token,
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
        smtp: None,
    }
}

async fn app_dengan_guard() -> (Router, AppState) {
    let pool = MySqlPool::connect(TEST_DATABASE_URL)
        .await
        .expect("database noto_test harus bisa diakses");
    let state = AppState::new(pool, config());

    let auth = AuthGuard::new(state.config.clone(), state.pool.clone());

    let app = Router::new()
        .route("/cek", get(|| async { "ok" }))
        .route_layer(axum_middleware::from_fn_with_state(
            PermissionGuard::new(Arc::clone(&state.permissions), "identity.user.read"),
            middleware::permission,
        ))
        .route_layer(axum_middleware::from_fn_with_state(auth, middleware::auth))
        .with_state(state.clone());

    (app, state)
}

/// Membuat user + sesi aktif, lalu menerbitkan token untuknya.
async fn terbit_token(state: &AppState, role: &str) -> String {
    let hash = hash_password("rahasia123").expect("hash password sukses");
    let user = User::new(
        format!("guard-{}@contoh.com", Uuid::now_v7()),
        hash,
        None,
        Some(role.to_string()),
    )
    .expect("data user valid");

    SqlxUserRepository::new(state.pool.clone())
        .create(&user)
        .await
        .expect("insert user sukses");

    let token =
        jwt::issue(user.id, role, &state.config.jwt_secret, 60).expect("penerbitan token sukses");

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

async fn panggil(app: Router, token: Option<&str>) -> StatusCode {
    let mut request = Request::builder().uri("/cek");
    if let Some(token) = token {
        request = request.header("authorization", format!("Bearer {token}"));
    }

    let request = request.body(Body::empty()).expect("request valid");
    app.oneshot(request)
        .await
        .expect("handler berjalan")
        .status()
}

#[tokio::test]
#[serial]
async fn user_tanpa_permission_mendapat_403() {
    let (app, state) = app_dengan_guard().await;
    let token = terbit_token(&state, "kasir").await;

    assert_eq!(panggil(app, Some(&token)).await, StatusCode::FORBIDDEN);
}

#[tokio::test]
#[serial]
async fn admin_lolos_tanpa_menyentuh_role_permissions() {
    let (app, state) = app_dengan_guard().await;
    let token = terbit_token(&state, "admin").await;

    assert_eq!(panggil(app, Some(&token)).await, StatusCode::OK);
}

#[tokio::test]
#[serial]
async fn tanpa_token_mendapat_401() {
    let (app, _) = app_dengan_guard().await;

    assert_eq!(panggil(app, None).await, StatusCode::UNAUTHORIZED);
}
