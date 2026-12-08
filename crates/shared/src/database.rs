//! Koneksi database MySQL (sqlx).
//!
//! Format URL: `mysql://user:password@host:port/nama_database`.
//! Jika user tanpa password, tulis `mysql://root@127.0.0.1:3306/noto`.

use std::time::Duration;

use sqlx::mysql::{MySqlPool, MySqlPoolOptions};

/// Membuat pool koneksi MySQL dengan batas koneksi yang wajar untuk satu proses API.
pub async fn connect(database_url: &str) -> Result<MySqlPool, sqlx::Error> {
    MySqlPoolOptions::new()
        .max_connections(10)
        .min_connections(1)
        .acquire_timeout(Duration::from_secs(5))
        .connect(database_url)
        .await
}
