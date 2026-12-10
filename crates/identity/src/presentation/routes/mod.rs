//! Router modul identity.
//!
//! Dipisah menjadi `auth`, `users`, dan `roles` agar satu file tetap di bawah
//! 300 baris (aturan 21.4).

pub mod auth;
pub mod roles;
pub mod users;

use axum::{
    Router,
    routing::{get, post, put},
};
use shared::state::AppState;

/// Route publik: daftar, login, dan refresh.
///
/// `refresh` sengaja publik karena token yang ditukar boleh sudah lewat `exp`;
/// handler-nya sendiri memeriksa `user_sessions`.
pub fn public_router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/identity/register", post(auth::register))
        .route("/api/v1/identity/login", post(auth::login))
        .route("/api/v1/identity/refresh", post(auth::refresh))
}

/// Route privat; middleware `auth` dipasang `apps/api` pada router ini.
///
/// Berbeda dari modul lain, fungsi ini menerima `&AppState` karena sebagian
/// route butuh `PermissionChecker` sebagai state middleware per route.
/// Permission dicek per kelompok route di `users::routes` dan `roles::routes`.
pub fn router(state: &AppState) -> Router<AppState> {
    Router::new()
        .route("/api/v1/identity/logout", post(auth::logout))
        .route("/api/v1/identity/me", get(auth::me))
        .route(
            "/api/v1/identity/me/password",
            put(auth::change_own_password),
        )
        .merge(users::routes(state))
        .merge(roles::routes(state))
}
