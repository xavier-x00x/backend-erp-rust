//! Test middleware auth terhadap status sesi di `noto_test`.
//!
//! Yang diuji: token dengan tanda tangan sah **tetap** ditolak `401` bila sesi
//! di `user_sessions` sudah dicabut, sudah lewat `expires_at`, atau tidak ada.
//! Siapkan database seperti `login_flow_db.rs` (0001 + 0003).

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
    middleware::{self, AuthGuard},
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

async fn app_terlindung() -> (Router, AppState) {
    let pool = MySqlPool::connect(TEST_DATABASE_URL)
        .await
        .expect("database noto_test harus bisa diakses");
    let state = AppState::new(pool, config());
    let auth = AuthGuard::new(state.config.clone(), state.pool.clone());

    let app = Router::new()
        .route("/cek", get(|| async { "ok" }))
        .route_layer(axum_middleware::from_fn_with_state(auth, middleware::auth))
        .with_state(state.clone());

    (app, state)
}

/// Membuat user aktif + token JWT yang masih berlaku. Sesi **belum** disimpan;
/// pemanggil yang mengatur status sesinya.
async fn user_dan_token(state: &AppState) -> (Uuid, String) {
    let hash = hash_password("rahasia123").expect("hash password sukses");
    let user = User::new(
        format!("sesi-{}@contoh.com", Uuid::now_v7()),
        hash,
        None,
        Some("kasir".into()),
    )
    .expect("data user valid");

    SqlxUserRepository::new(state.pool.clone())
        .create(&user)
        .await
        .expect("insert user sukses");

    let token = jwt::issue(user.id, "kasir", SECRET, 3600).expect("penerbitan token sukses");

    (user.id, token)
}

async fn simpan_sesi(state: &AppState, user_id: Uuid, token: &str, expires_at: Timestamp) {
    SqlxSessionRepository::new(state.pool.clone())
        .create(&Session {
            id: Uuid::now_v7(),
            user_id,
            token_hash: hash_token(token),
            expires_at,
            revoked_at: None,
            created_at: Timestamp::now(),
        })
        .await
        .expect("insert sesi sukses");
}

fn dalam_sejam() -> Timestamp {
    Timestamp::from_second(Timestamp::now().as_second() + 3600).expect("timestamp valid")
}

async fn panggil(app: Router, token: &str) -> StatusCode {
    let request = Request::builder()
        .uri("/cek")
        .header("authorization", format!("Bearer {token}"))
        .body(Body::empty())
        .expect("request valid");

    app.oneshot(request)
        .await
        .expect("handler berjalan")
        .status()
}

#[tokio::test]
#[serial]
async fn sesi_aktif_diterima() {
    let (app, state) = app_terlindung().await;
    let (user_id, token) = user_dan_token(&state).await;
    simpan_sesi(&state, user_id, &token, dalam_sejam()).await;

    assert_eq!(panggil(app, &token).await, StatusCode::OK);
}

#[tokio::test]
#[serial]
async fn sesi_dicabut_ditolak_401() {
    let (app, state) = app_terlindung().await;
    let (user_id, token) = user_dan_token(&state).await;
    simpan_sesi(&state, user_id, &token, dalam_sejam()).await;

    SqlxSessionRepository::new(state.pool.clone())
        .revoke_by_token_hash(&hash_token(&token))
        .await
        .expect("pencabutan sesi sukses");

    assert_eq!(panggil(app, &token).await, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
#[serial]
async fn sesi_kedaluwarsa_ditolak_401() {
    let (app, state) = app_terlindung().await;
    let (user_id, token) = user_dan_token(&state).await;
    // JWT masih berlaku satu jam; yang kedaluwarsa adalah baris sesinya.
    let masa_lalu = Timestamp::from_second(Timestamp::now().as_second() - 60).expect("valid");
    simpan_sesi(&state, user_id, &token, masa_lalu).await;

    assert_eq!(panggil(app, &token).await, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
#[serial]
async fn token_tanpa_baris_sesi_ditolak_401() {
    let (app, state) = app_terlindung().await;
    let (_, token) = user_dan_token(&state).await;

    assert_eq!(panggil(app, &token).await, StatusCode::UNAUTHORIZED);
}
