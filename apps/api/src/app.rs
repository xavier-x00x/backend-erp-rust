//! Penyusunan router: route publik, route privat, dan layer bersama.

use axum::{Router, extract::State, middleware as axum_middleware, routing::get};
use shared::{error::AppError, middleware};
use tower_http::trace::TraceLayer;

pub use shared::state::AppState;

/// Membangun router lengkap.
///
/// Urutan layer dari luar ke dalam: `TraceLayer` → `auth` → `permission`.
/// Route modul cukup didaftarkan di router `private` agar ikut middleware auth;
/// permission dicek per kelompok route di dalam modulnya.
pub fn router(state: AppState) -> Router {
    let public = Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
        // Login satu-satunya endpoint identity yang tidak butuh token.
        .merge(identity::public_router());

    let private = Router::new()
        .merge(identity::router(&state))
        .merge(catalog::presentation::router())
        .merge(finance::router())
        .merge(inventory::router())
        .merge(purchasing::router())
        .route_layer(axum_middleware::from_fn_with_state(
            middleware::AuthGuard::new(state.config.clone(), state.pool.clone()),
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
