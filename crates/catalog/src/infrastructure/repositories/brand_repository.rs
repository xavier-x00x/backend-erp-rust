//! Implementasi [`BrandRepository`] dengan sqlx dan MySQL.
//!
//! Semua SQL brand ada di file ini (`rules.md` 3.1). Placeholder MySQL `?`,
//! UUID di-bind sebagai `String` karena kolomnya `CHAR(36)`.

use shared::{error::AppError, time_conv::ts_to_sql};
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::{
    domain::brand::Brand, infrastructure::models::BrandRow,
    ports::brand_repository::BrandRepository,
};

/// Repository brand berbasis pool MySQL bersama.
pub struct SqlxBrandRepository {
    pool: MySqlPool,
}

impl SqlxBrandRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl BrandRepository for SqlxBrandRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Brand>, AppError> {
        let row = sqlx::query_as::<_, BrandRow>(
            "SELECT id, name, description, is_active, created_at, updated_at FROM brands \
             WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn find_by_name(&self, name: &str) -> Result<Option<Brand>, AppError> {
        let row = sqlx::query_as::<_, BrandRow>(
            "SELECT id, name, description, is_active, created_at, updated_at FROM brands \
             WHERE name = ? LIMIT 1",
        )
        .bind(name.trim())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Brand>, AppError> {
        let rows = sqlx::query_as::<_, BrandRow>(
            "SELECT id, name, description, is_active, created_at, updated_at FROM brands \
             ORDER BY name ASC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn count(&self) -> Result<u64, AppError> {
        // `COUNT(*)` di MySQL kembali sebagai BIGINT; cast ke SIGNED agar sqlx
        // pasti membacanya sebagai i64.
        let total: i64 = sqlx::query_scalar("SELECT CAST(COUNT(*) AS SIGNED) FROM brands")
            .fetch_one(&self.pool)
            .await?;

        Ok(total as u64)
    }

    async fn create(&self, brand: &Brand) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO brands (id, name, description, is_active, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(brand.id.to_string())
        .bind(&brand.name)
        .bind(&brand.description)
        .bind(brand.is_active)
        .bind(ts_to_sql(brand.created_at))
        .bind(ts_to_sql(brand.updated_at))
        .execute(&self.pool)
        .await
        .map_err(|err| {
            // Pengaman terakhir jika dua request membuat nama sama bersamaan:
            // unique index menolak, dan klien tetap menerima 409 yang jelas.
            if err
                .as_database_error()
                .is_some_and(|db| db.is_unique_violation())
            {
                AppError::conflict("nama brand sudah dipakai")
            } else {
                AppError::from(err)
            }
        })?;

        Ok(())
    }

    async fn update(&self, brand: &Brand) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE brands SET name = ?, description = ?, is_active = ?, updated_at = ? WHERE id = ?",
        )
        .bind(&brand.name)
        .bind(&brand.description)
        .bind(brand.is_active)
        .bind(ts_to_sql(brand.updated_at))
        .bind(brand.id.to_string())
        .execute(&self.pool)
        .await
        .map_err(|err| {
            if err
                .as_database_error()
                .is_some_and(|db| db.is_unique_violation())
            {
                AppError::conflict("nama brand sudah dipakai")
            } else {
                AppError::from(err)
            }
        })?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("brand tidak ditemukan"));
        }

        Ok(())
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let id = id.to_string();

        // Cek keberadaan tanpa filter status: nonaktifkan ulang tetap sukses,
        // dan `NotFound` hanya untuk ID yang tidak ada. Jadi hasilnya tidak
        // bergantung pada hitungan baris yang berubah.
        let ada: Option<String> = sqlx::query_scalar("SELECT id FROM brands WHERE id = ?")
            .bind(&id)
            .fetch_optional(&self.pool)
            .await?;
        if ada.is_none() {
            return Err(AppError::not_found("brand tidak ditemukan"));
        }

        sqlx::query(
            "UPDATE brands SET is_active = ?, updated_at = CURRENT_TIMESTAMP(6) WHERE id = ?",
        )
        .bind(active)
        .bind(&id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
