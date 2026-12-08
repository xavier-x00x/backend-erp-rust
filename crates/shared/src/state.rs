//! State yang dibagikan ke seluruh handler HTTP.
//!
//! Diletakkan di `shared`, bukan di `apps/api`, supaya setiap crate modul bisa
//! mengekspor `router() -> Router<AppState>` tanpa membuat dependensi siklik
//! ke `apps/api` (lihat `rules.md` bagian 2 nomor 4).

use std::{sync::Arc, time::Duration};

use sqlx::MySqlPool;

use crate::{config::Config, permission::PermissionChecker, rate_limit::RateLimiter};

/// Batas percobaan login per email+IP pada satu jendela waktu
/// (`MIGRATION_PLAN.md` Fase 5, aturan khusus 3).
pub const LOGIN_MAX_ATTEMPTS: u32 = 5;

/// Panjang jendela pembatas login.
pub const LOGIN_WINDOW: Duration = Duration::from_secs(60);

/// Isi state HTTP. Semua field `Clone`, jadi aman dibagikan antar request.
#[derive(Clone)]
pub struct AppState {
    pub pool: MySqlPool,
    pub config: Config,
    pub permissions: Arc<PermissionChecker>,
    /// Penghitung percobaan login. Di memori proses, bukan di database.
    pub login_limiter: Arc<RateLimiter>,
}

impl AppState {
    /// Membuat state sekali saat startup, bukan per request.
    pub fn new(pool: MySqlPool, config: Config) -> Self {
        let permissions = Arc::new(PermissionChecker::new(pool.clone()));
        let login_limiter = Arc::new(RateLimiter::new(LOGIN_MAX_ATTEMPTS, LOGIN_WINDOW));

        Self {
            pool,
            config,
            permissions,
            login_limiter,
        }
    }
}
