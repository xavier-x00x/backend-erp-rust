use api::{AppState, router};
use clap::{Parser, Subcommand};
use identity::{
    infrastructure::repositories::session_repository::SqlxSessionRepository,
    ports::session_repository::SessionRepository,
};
use shared::{config::Config, database};
use sqlx::MySqlPool;

/// Perintah baris perintah server noto.
#[derive(Debug, Parser)]
#[command(name = "api", about = "Server HTTP noto dan perintah operasional")]
struct Cli {
    #[command(subcommand)]
    command: Option<Perintah>,
}

#[derive(Debug, Subcommand)]
enum Perintah {
    /// Menjalankan server HTTP (default bila subcommand tidak diberikan).
    Serve,
    /// Menghapus baris `user_sessions` yang sudah dicabut atau kedaluwarsa.
    PurgeSessions,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // `.env` opsional: di server sungguhan nilainya bisa datang dari environment.
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .json()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,sqlx=warn".into()),
        )
        .init();

    // Parsing argumen lebih dulu supaya `--help` tidak perlu koneksi database.
    let command = Cli::parse().command.unwrap_or(Perintah::Serve);
    let config = Config::from_env()?;
    let pool = database::connect(&config.database_url).await?;
    tracing::info!("koneksi database siap");

    match command {
        Perintah::Serve => serve(pool, config).await,
        Perintah::PurgeSessions => purge_sessions(pool).await,
    }
}

/// Menjalankan server HTTP sampai proses dihentikan.
async fn serve(pool: MySqlPool, config: Config) -> anyhow::Result<()> {
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], config.app_port));
    let app = router(AppState::new(pool, config));

    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(%addr, "server berjalan");

    let shutdown = async {
        #[cfg(unix)]
        {
            use tokio::signal::unix::{SignalKind, signal};

            let mut sigterm =
                signal(SignalKind::terminate()).expect("gagal memasang handler SIGTERM");
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {}
                _ = sigterm.recv() => {}
            }
        }

        #[cfg(not(unix))]
        {
            let _ = tokio::signal::ctrl_c().await;
        }

        tracing::info!("sinyal berhenti diterima");
    };

    // Connect info dipakai pembatas login untuk mengenali IP pemanggil.
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown)
    .await?;

    Ok(())
}

/// Membersihkan sesi mati sekali jalan, lalu keluar.
///
/// Yang dihapus hanya sesi yang **tidak mungkin** dipakai lagi: sudah dicabut
/// (`revoked_at` terisi) atau sudah lewat `expires_at`. Sesi aktif tidak
/// tersentuh, jadi perintah ini aman dijalankan kapan saja, termasuk saat
/// server hidup. Middleware auth sudah menolak sesi mati, jadi tidak ada
/// perubahan perilaku login; yang berkurang hanya ukuran tabel.
async fn purge_sessions(pool: MySqlPool) -> anyhow::Result<()> {
    let sessions = SqlxSessionRepository::new(pool);
    let dihapus = sessions.purge_inactive().await?;

    println!("{dihapus} baris user_sessions dihapus (dicabut atau kedaluwarsa)");
    Ok(())
}
