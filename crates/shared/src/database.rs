//! Koneksi database MySQL (sqlx) dan pemeriksaan keberadaan baris.
//!
//! Format URL: `mysql://user:password@host:port/nama_database`.
//! Jika user tanpa password, tulis `mysql://root@127.0.0.1:3306/noto`.

use std::time::Duration;

use sqlx::{
    AssertSqlSafe, Executor, MySql,
    mysql::{MySqlPool, MySqlPoolOptions},
};

use crate::error::AppError;

/// Membuat pool koneksi MySQL dengan batas koneksi yang wajar untuk satu proses API.
pub async fn connect(database_url: &str) -> Result<MySqlPool, sqlx::Error> {
    MySqlPoolOptions::new()
        .max_connections(10)
        .min_connections(1)
        .acquire_timeout(Duration::from_secs(5))
        .connect(database_url)
        .await
}

/// Memastikan baris dengan `id` ada, tanpa melihat kolom status.
///
/// Dipakai endpoint nonaktifkan dan hapus lunak: menonaktifkan baris yang
/// sudah nonaktif tetap sukses, jadi `NotFound` hanya untuk ID yang tidak
/// pernah ada. Hasilnya tidak bergantung pada `rows_affected` sesudah UPDATE.
///
/// `table` adalah nama tabel milik kode sendiri, bukan masukan pengguna.
pub async fn ensure_exists<'e, E>(
    executor: E,
    table: &str,
    id: &str,
    not_found: &str,
) -> Result<(), AppError>
where
    E: Executor<'e, Database = MySql>,
{
    let sql = format!("SELECT id FROM {table} WHERE id = ?");
    let ada: Option<String> = sqlx::query_scalar(AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(executor)
        .await?;

    if ada.is_none() {
        return Err(AppError::not_found(not_found));
    }

    Ok(())
}
