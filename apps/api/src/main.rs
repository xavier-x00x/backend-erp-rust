use axum::{
    Router,
    extract::State,
    routing::get,
};
use shared::{config::Config, database, error::AppError};
use sqlx::MySqlPool;
use tower_http::trace::TraceLayer;

/// State yang dibagi ke seluruh handler. Pool `Clone` dan aman dibagikan.
#[derive(Clone)]
struct AppState {
    pool: MySqlPool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // `.env` opsional: di server sungguhan nilainya bisa datang dari environment.
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,sqlx=warn".into()),
        )
        .init();

    let config = Config::from_env()?;
    let pool = database::connect(&config.database_url).await?;
    tracing::info!("koneksi database siap");

    let state = AppState { pool };

    let app = Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
        .with_state(state)
        .layer(TraceLayer::new_for_http());

    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], config.app_port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("server berjalan di http://{addr}");
    axum::serve(listener, app).await?;
    Ok(())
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
