//! Pengecekan permission berbasis tabel `role_permissions`.
//!
//! Hasil lookup di-cache 60 detik di memori proses agar setiap request tidak
//! memukul database. Cache sengaja sederhana: satu entri per pasangan
//! (role, permission), dibuang saat kedaluwarsa.

use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use sqlx::MySqlPool;
use tokio::sync::RwLock;

use crate::error::AppError;

/// Umur satu entri cache. Cukup pendek agar perubahan permission segera terasa.
const TTL: Duration = Duration::from_secs(60);

/// Role yang selalu lolos pengecekan permission.
const ADMIN_ROLE: &str = "admin";

#[derive(Debug, Clone, Copy)]
struct Entry {
    allowed: bool,
    expires_at: Instant,
}

/// Pemeriksa permission dengan cache in-memory.
pub struct PermissionChecker {
    pool: MySqlPool,
    cache: Arc<RwLock<HashMap<(String, String), Entry>>>,
}

impl PermissionChecker {
    pub fn new(pool: MySqlPool) -> Self {
        Self {
            pool,
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Apakah `role` memiliki permission berkode `permission`?
    ///
    /// Role `admin` selalu `true` tanpa menyentuh database.
    pub async fn has(&self, role: &str, permission: &str) -> Result<bool, AppError> {
        if role == ADMIN_ROLE {
            return Ok(true);
        }

        let key = (role.to_string(), permission.to_string());

        // Lock hanya dipegang selama membaca, tidak melewati `.await` lain.
        let cached = {
            let guard = self.cache.read().await;
            guard.get(&key).copied()
        };
        if let Some(entry) = cached
            && entry.expires_at > Instant::now()
        {
            return Ok(entry.allowed);
        }

        let allowed = self.lookup(role, permission).await?;

        {
            let mut guard = self.cache.write().await;
            guard.insert(
                key,
                Entry {
                    allowed,
                    expires_at: Instant::now() + TTL,
                },
            );
        }

        Ok(allowed)
    }

    async fn lookup(&self, role: &str, permission: &str) -> Result<bool, AppError> {
        // `CAST(... AS SIGNED)` membuat tipe hasil pasti `i64` di MySQL,
        // tidak bergantung pada jenis BIGINT UNSIGNED dari COUNT.
        let total: i64 = sqlx::query_scalar(
            "SELECT CAST(COUNT(*) AS SIGNED) \
             FROM role_permissions rp \
             JOIN roles r ON r.id = rp.role_id \
             JOIN permissions p ON p.id = rp.permission_id \
             WHERE r.name = ? AND p.code = ?",
        )
        .bind(role)
        .bind(permission)
        .fetch_one(&self.pool)
        .await?;

        Ok(total > 0)
    }
}

/// State untuk middleware `permission` pada satu route.
#[derive(Clone)]
pub struct PermissionState {
    pub checker: Arc<PermissionChecker>,
    permission: &'static str,
}

impl PermissionState {
    pub fn new(checker: Arc<PermissionChecker>, permission: &'static str) -> Self {
        Self {
            checker,
            permission,
        }
    }

    pub fn permission(&self) -> &'static str {
        self.permission
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pool malas konek: cukup untuk menguji jalur yang tidak menyentuh database.
    fn checker_tanpa_koneksi() -> PermissionChecker {
        let pool = MySqlPool::connect_lazy("mysql://root@127.0.0.1:3306/noto")
            .expect("URL database valid");
        PermissionChecker::new(pool)
    }

    #[tokio::test]
    async fn admin_selalu_diizinkan() {
        let checker = checker_tanpa_koneksi();

        let allowed = checker
            .has("admin", "permission.yang.tidak.ada")
            .await
            .expect("admin tidak butuh database");

        assert!(allowed);
    }
}
