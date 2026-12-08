//! Penyusunan router: route publik, route privat, dan layer bersama.

use std::sync::Arc;

use axum::{Json, Router, extract::State, middleware as axum_middleware, routing::get};
use shared::{
    error::AppError,
    middleware::{self, AuthUser},
    response::ApiResponse,
};
use tower_http::trace::TraceLayer;
use uuid::Uuid;

pub use shared::state::AppState;

/// Membangun router lengkap.
///
/// Urutan layer dari luar ke dalam: `TraceLayer` → `auth` → `permission`.
/// Route modul cukup didaftarkan di router `private` agar ikut middleware auth.
pub fn router(state: AppState) -> Router {
    let public = Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready));

    // Rute demo Fase 3 untuk membuktikan middleware permission bekerja.
    // Diganti route modul sebenarnya pada Fase 5.
    let demo_permission = Router::new()
        .route("/api/v1/identity/ping", get(ping))
        .route_layer(axum_middleware::from_fn_with_state(
            middleware::require_permission(Arc::clone(&state.permissions), "system.manage"),
            middleware::permission,
        ));

    let private = Router::new()
        .route("/api/v1/identity/me", get(me))
        .merge(demo_permission)
        .merge(catalog::presentation::router())
        .route_layer(axum_middleware::from_fn_with_state(
            state.config.clone(),
            middleware::auth,
        ));

    public
        .merge(private)
        .with_state(state)
        .layer(TraceLayer::new_for_http())
}

/// Proses hidup. Tidak menyentuh database.
async fn health() -> &'static str {
    "ok"
}

/// Database bisa diakses.
async fn ready(State(state): State<AppState>) -> Result<&'static str, AppError> {
    sqlx::query("SELECT 1").execute(&state.pool).await?;
    Ok("ready")
}

/// Isi token yang sedang dipakai.
#[derive(Debug, serde::Serialize)]
pub struct MeResponse {
    pub user_id: Uuid,
    pub role: String,
}

/// Membuktikan middleware auth menyisipkan [`AuthUser`] dengan benar.
async fn me(user: AuthUser) -> Json<ApiResponse<MeResponse>> {
    Json(ApiResponse::ok(MeResponse {
        user_id: user.user_id,
        role: user.role,
    }))
}

/// Membuktikan middleware permission berjalan setelah auth.
async fn ping(user: AuthUser) -> Json<ApiResponse<String>> {
    Json(ApiResponse::ok(format!("pong untuk role {}", user.role)))
}
