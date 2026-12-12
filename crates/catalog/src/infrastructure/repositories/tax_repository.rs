//! Implementasi [`TaxRepository`] dengan sqlx dan MySQL.

use shared::{error::AppError, time_conv::ts_to_sql};
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::{
    domain::tax::Tax, infrastructure::models::TaxRow, ports::tax_repository::TaxRepository,
};

/// Repository pajak berbasis pool MySQL bersama.
pub struct SqlxTaxRepository {
    pool: MySqlPool,
}

impl SqlxTaxRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl TaxRepository for SqlxTaxRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Tax>, AppError> {
        let row = sqlx::query_as::<_, TaxRow>(
            "SELECT id, code, name, rate, is_active, created_at, updated_at \
             FROM taxes WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn find_by_code(&self, code: &str) -> Result<Option<Tax>, AppError> {
        let row = sqlx::query_as::<_, TaxRow>(
            "SELECT id, code, name, rate, is_active, created_at, updated_at \
             FROM taxes WHERE code = ? LIMIT 1",
        )
        .bind(code.trim())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Tax>, AppError> {
        let rows = sqlx::query_as::<_, TaxRow>(
            "SELECT id, code, name, rate, is_active, created_at, updated_at \
             FROM taxes ORDER BY name ASC, code ASC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn count(&self) -> Result<u64, AppError> {
        let total: i64 = sqlx::query_scalar("SELECT CAST(COUNT(*) AS SIGNED) FROM taxes")
            .fetch_one(&self.pool)
            .await?;

        Ok(total as u64)
    }

    async fn create(&self, tax: &Tax) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO taxes (id, code, name, rate, is_active, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(tax.id.to_string())
        .bind(&tax.code)
        .bind(&tax.name)
        .bind(&tax.rate)
        .bind(tax.is_active)
        .bind(ts_to_sql(tax.created_at))
        .bind(ts_to_sql(tax.updated_at))
        .execute(&self.pool)
        .await
        .map_err(|err| {
            if err
                .as_database_error()
                .is_some_and(|db| db.is_unique_violation())
            {
                AppError::conflict("kode pajak sudah dipakai")
            } else {
                AppError::from(err)
            }
        })?;

        Ok(())
    }

    async fn update(&self, tax: &Tax) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE taxes SET code = ?, name = ?, rate = ?, is_active = ?, updated_at = ? WHERE id = ?",
        )
        .bind(&tax.code)
        .bind(&tax.name)
        .bind(&tax.rate)
        .bind(tax.is_active)
        .bind(ts_to_sql(tax.updated_at))
        .bind(tax.id.to_string())
        .execute(&self.pool)
        .await
        .map_err(|err| {
            if err
                .as_database_error()
                .is_some_and(|db| db.is_unique_violation())
            {
                AppError::conflict("kode pajak sudah dipakai")
            } else {
                AppError::from(err)
            }
        })?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("pajak tidak ditemukan"));
        }

        Ok(())
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let id = id.to_string();

        // Cek keberadaan tanpa filter status: nonaktifkan ulang tetap sukses,
        // dan `NotFound` hanya untuk ID yang tidak ada. Jadi hasilnya tidak
        // bergantung pada hitungan baris yang berubah.
        let ada: Option<String> = sqlx::query_scalar("SELECT id FROM taxes WHERE id = ?")
            .bind(&id)
            .fetch_optional(&self.pool)
            .await?;
        if ada.is_none() {
            return Err(AppError::not_found("pajak tidak ditemukan"));
        }

        sqlx::query(
            "UPDATE taxes SET is_active = ?, updated_at = CURRENT_TIMESTAMP(6) WHERE id = ?",
        )
        .bind(active)
        .bind(&id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
