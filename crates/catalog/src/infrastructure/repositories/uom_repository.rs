//! Implementasi [`UomRepository`] dengan sqlx dan MySQL.

use shared::{error::AppError, time_conv::ts_to_sql};
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::{
    domain::uom::Uom, infrastructure::models::UomRow, ports::uom_repository::UomRepository,
};

/// Repository satuan berbasis pool MySQL bersama.
pub struct SqlxUomRepository {
    pool: MySqlPool,
}

impl SqlxUomRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl UomRepository for SqlxUomRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Uom>, AppError> {
        let row = sqlx::query_as::<_, UomRow>(
            "SELECT id, code, name, abbreviation, is_active, created_at, updated_at \
             FROM uoms WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn find_by_code(&self, code: &str) -> Result<Option<Uom>, AppError> {
        let row = sqlx::query_as::<_, UomRow>(
            "SELECT id, code, name, abbreviation, is_active, created_at, updated_at \
             FROM uoms WHERE code = ? LIMIT 1",
        )
        .bind(code.trim())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Uom>, AppError> {
        let rows = sqlx::query_as::<_, UomRow>(
            "SELECT id, code, name, abbreviation, is_active, created_at, updated_at \
             FROM uoms ORDER BY name ASC, code ASC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn count(&self) -> Result<u64, AppError> {
        let total: i64 = sqlx::query_scalar("SELECT CAST(COUNT(*) AS SIGNED) FROM uoms")
            .fetch_one(&self.pool)
            .await?;

        Ok(total as u64)
    }

    async fn create(&self, uom: &Uom) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO uoms (id, code, name, abbreviation, is_active, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(uom.id.to_string())
        .bind(&uom.code)
        .bind(&uom.name)
        .bind(&uom.abbreviation)
        .bind(uom.is_active)
        .bind(ts_to_sql(uom.created_at))
        .bind(ts_to_sql(uom.updated_at))
        .execute(&self.pool)
        .await
        .map_err(|err| {
            if err
                .as_database_error()
                .is_some_and(|db| db.is_unique_violation())
            {
                AppError::conflict("kode satuan sudah dipakai")
            } else {
                AppError::from(err)
            }
        })?;

        Ok(())
    }

    async fn update(&self, uom: &Uom) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE uoms SET code = ?, name = ?, abbreviation = ?, is_active = ?, updated_at = ? WHERE id = ?",
        )
        .bind(&uom.code)
        .bind(&uom.name)
        .bind(&uom.abbreviation)
        .bind(uom.is_active)
        .bind(ts_to_sql(uom.updated_at))
        .bind(uom.id.to_string())
        .execute(&self.pool)
        .await
        .map_err(|err| {
            if err
                .as_database_error()
                .is_some_and(|db| db.is_unique_violation())
            {
                AppError::conflict("kode satuan sudah dipakai")
            } else {
                AppError::from(err)
            }
        })?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("satuan tidak ditemukan"));
        }

        Ok(())
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let id = id.to_string();

        // Cek keberadaan tanpa filter status: nonaktifkan ulang tetap sukses,
        // dan `NotFound` hanya untuk ID yang tidak ada. Jadi hasilnya tidak
        // bergantung pada hitungan baris yang berubah.
        let ada: Option<String> = sqlx::query_scalar("SELECT id FROM uoms WHERE id = ?")
            .bind(&id)
            .fetch_optional(&self.pool)
            .await?;
        if ada.is_none() {
            return Err(AppError::not_found("satuan tidak ditemukan"));
        }

        sqlx::query(
            "UPDATE uoms SET is_active = ?, updated_at = CURRENT_TIMESTAMP(6) WHERE id = ?",
        )
        .bind(active)
        .bind(&id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
