//! Pengecekan sesi login di setiap request terautentikasi.
//!
//! Header saja tidak cukup: token yang tanda tangannya sah tetap harus punya
//! baris `user_sessions` yang belum dicabut (`revoked_at IS NULL`) dan belum
//! kedaluwarsa (`expires_at`). Tanpa cek ini, logout tidak berpengaruh apa pun
//! sampai `exp` pada JWT habis.
//!
//! Query memakai unique index `uq_user_sessions_token_hash` (migrasi `0003`),
//! jadi biayanya satu lookup indeks per request. Hasilnya **tidak** di-cache
//! agar pencabutan sesi langsung terasa.

use sqlx::MySqlPool;

use crate::error::AppError;

/// Pemeriksa status sesi berbasis tabel `user_sessions`.
pub struct SessionChecker {
    pool: MySqlPool,
}

impl SessionChecker {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    /// `true` hanya bila sesi dengan hash tersebut ada, belum dicabut, dan
    /// `expires_at` masih di masa depan.
    pub async fn is_active(&self, token_hash: &str) -> Result<bool, AppError> {
        // `CAST(... AS SIGNED)` membuat tipe hasil pasti `i64`, tidak bergantung
        // pada jenis BIGINT UNSIGNED dari COUNT.
        let total: i64 = sqlx::query_scalar(
            "SELECT CAST(COUNT(*) AS SIGNED) \
             FROM user_sessions us \
             JOIN users u ON u.id = us.user_id \
             WHERE us.token_hash = ? \
               AND us.revoked_at IS NULL \
               AND us.expires_at > CURRENT_TIMESTAMP(6) \
               AND u.is_active = TRUE",
        )
        .bind(token_hash)
        .fetch_one(&self.pool)
        .await?;

        Ok(total > 0)
    }
}
