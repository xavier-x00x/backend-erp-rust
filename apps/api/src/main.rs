use api::{AppState, router};
use shared::{config::Config, database};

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

    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], config.app_port));
    let app = router(AppState::new(pool, config));

    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("server berjalan di http://{addr}");

    // Connect info dipakai pembatas login untuk mengenali IP pemanggil.
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await?;
    Ok(())
}
