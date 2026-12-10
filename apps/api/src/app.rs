//! Penyusunan router: route publik, route privat, dan layer bersama.

use std::sync::Arc;

use axum::{Router, extract::State, middleware as axum_middleware, routing::get};
use shared::{error::AppError, middleware};
use system::ports::proposal_processor::ProposalRegistry;
use tower_http::trace::TraceLayer;

pub use shared::state::AppState;

/// Membangun router lengkap.
///
/// Urutan layer dari luar ke dalam: `TraceLayer` → `auth` → `permission`.
/// Route modul cukup didaftarkan di router `private` agar ikut middleware auth;
/// permission dicek per kelompok route di dalam modulnya.
pub fn router(state: AppState) -> Router {
    // Modul pemilik data mendaftarkan pemroses maker-checker miliknya di sini.
    // Modul system sendiri tidak pernah menyentuh tabel modul lain.
    let mut proposals = ProposalRegistry::new();
    catalog::proposal_processor::register_proposal_processors(&mut proposals, state.pool.clone());
    purchasing::proposal_processor::register_proposal_processors(
        &mut proposals,
        state.pool.clone(),
    );
    let proposals = Arc::new(proposals);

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
        .merge(purchasing::router(&state))
        .merge(sales::router())
        .merge(system::router(proposals))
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
