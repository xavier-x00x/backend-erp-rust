//! State yang dibagikan ke seluruh handler HTTP.
//!
//! Diletakkan di `shared`, bukan di `apps/api`, supaya setiap crate modul bisa
//! mengekspor `router() -> Router<AppState>` tanpa membuat dependensi siklik
//! ke `apps/api` (lihat `rules.md` bagian 2 nomor 4).

use std::sync::Arc;

use sqlx::MySqlPool;

use crate::{config::Config, permission::PermissionChecker};

/// Isi state HTTP. Semua field `Clone`, jadi aman dibagikan antar request.
#[derive(Clone)]
pub struct AppState {
    pub pool: MySqlPool,
    pub config: Config,
    pub permissions: Arc<PermissionChecker>,
}

impl AppState {
    /// Membuat state sekali saat startup, bukan per request.
    pub fn new(pool: MySqlPool, config: Config) -> Self {
        let permissions = Arc::new(PermissionChecker::new(pool.clone()));

        Self {
            pool,
            config,
            permissions,
        }
    }
}
