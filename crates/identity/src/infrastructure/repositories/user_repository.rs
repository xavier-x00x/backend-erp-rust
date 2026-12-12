//! Implementasi [`UserRepository`] dengan sqlx dan MySQL.
//!
//! Filter daftar memakai `COALESCE(?, kolom)`: bila parameter `NULL`, kolom
//! dibandingkan dengan dirinya sendiri sehingga tidak memfilter apa pun. Ini
//! menghindari SQL yang dibentuk saat runtime (aturan 7.1 nomor 4).

use shared::{error::AppError, time_conv::ts_to_sql};
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::{
    domain::user::User,
    infrastructure::models::UserRow,
    ports::user_repository::{UserFilter, UserRepository},
};

/// Kolom yang selalu dipilih, sama dengan field [`UserRow`].
const COLUMNS: &str =
    "id, email, password_hash, full_name, is_active, role, created_at, updated_at";

const FILTER: &str = "WHERE is_active = COALESCE(?, is_active) AND role = COALESCE(?, role)";

/// Repository user berbasis pool MySQL bersama.
pub struct SqlxUserRepository {
    pool: MySqlPool,
}

impl SqlxUserRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl UserRepository for SqlxUserRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, AppError> {
        let row = sqlx::query_as::<_, UserRow>(
            "SELECT id, email, password_hash, full_name, \
             is_active, role, created_at, updated_at FROM users WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, AppError> {
        let row = sqlx::query_as::<_, UserRow>(
            "SELECT id, email, password_hash, full_name, is_active, role, created_at, \
             updated_at FROM users WHERE email = ? LIMIT 1",
        )
        .bind(email.trim().to_lowercase())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(
        &self,
        filter: &UserFilter,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<User>, AppError> {
        let query =
            format!("SELECT {COLUMNS} FROM users {FILTER} ORDER BY email ASC LIMIT ? OFFSET ?");

        let rows = sqlx::query_as::<_, UserRow>(sqlx::AssertSqlSafe(query))
            .bind(filter.is_active)
            .bind(filter.role.as_deref())
            .bind(i64::from(limit))
            .bind(i64::from(offset))
            .fetch_all(&self.pool)
            .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn count(&self, filter: &UserFilter) -> Result<u64, AppError> {
        let query = format!("SELECT CAST(COUNT(*) AS SIGNED) FROM users {FILTER}");
        let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(query))
            .bind(filter.is_active)
            .bind(filter.role.as_deref())
            .fetch_one(&self.pool)
            .await?;

        Ok(total as u64)
    }

    async fn create(&self, user: &User) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO users (id, email, password_hash, full_name, is_active, role, \
             created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(user.id.to_string())
        .bind(&user.email)
        .bind(&user.password_hash)
        .bind(&user.full_name)
        .bind(user.is_active)
        .bind(&user.role)
        .bind(ts_to_sql(user.created_at))
        .bind(ts_to_sql(user.updated_at))
        .execute(&self.pool)
        .await
        .map_err(|err| map_unique(err, "email sudah terdaftar"))?;

        Ok(())
    }

    async fn update_profile(&self, user: &User) -> Result<(), AppError> {
        let result =
            sqlx::query("UPDATE users SET full_name = ?, role = ?, updated_at = ? WHERE id = ?")
                .bind(&user.full_name)
                .bind(&user.role)
                .bind(ts_to_sql(user.updated_at))
                .bind(user.id.to_string())
                .execute(&self.pool)
                .await?;

        ensure_affected(result.rows_affected())
    }

    async fn update_password(&self, user: &User) -> Result<(), AppError> {
        let result = sqlx::query("UPDATE users SET password_hash = ?, updated_at = ? WHERE id = ?")
            .bind(&user.password_hash)
            .bind(ts_to_sql(user.updated_at))
            .bind(user.id.to_string())
            .execute(&self.pool)
            .await?;

        ensure_affected(result.rows_affected())
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let id = id.to_string();

        // Cek keberadaan tanpa filter status: menonaktifkan user yang sudah
        // nonaktif tetap sukses, dan `NotFound` hanya untuk ID yang tidak
        // pernah ada. Dengan begitu hasilnya tidak bergantung pada hitungan
        // baris yang berubah.
        let ada: Option<String> = sqlx::query_scalar("SELECT id FROM users WHERE id = ?")
            .bind(&id)
            .fetch_optional(&self.pool)
            .await?;
        if ada.is_none() {
            return Err(AppError::not_found("user tidak ditemukan"));
        }

        sqlx::query(
            "UPDATE users SET is_active = ?, updated_at = CURRENT_TIMESTAMP(6) WHERE id = ?",
        )
        .bind(active)
        .bind(&id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

fn ensure_affected(rows: u64) -> Result<(), AppError> {
    if rows == 0 {
        return Err(AppError::not_found("user tidak ditemukan"));
    }

    Ok(())
}

/// Menerjemahkan pelanggaran unique index menjadi `409` yang bisa dibaca klien.
pub(crate) fn map_unique(err: sqlx::Error, message: &str) -> AppError {
    if err
        .as_database_error()
        .is_some_and(|db| db.is_unique_violation())
    {
        AppError::conflict(message)
    } else {
        AppError::from(err)
    }
}
