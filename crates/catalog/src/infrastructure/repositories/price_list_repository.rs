//! Implementasi [`PriceListRepository`] dengan sqlx dan MySQL.

use shared::{error::AppError, time_conv::ts_to_sql};
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::{
    domain::price_list::PriceList, infrastructure::models::PriceListRow,
    ports::price_list_repository::PriceListRepository,
};

/// Repository daftar harga berbasis pool MySQL bersama.
pub struct SqlxPriceListRepository {
    pool: MySqlPool,
}

impl SqlxPriceListRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl PriceListRepository for SqlxPriceListRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PriceList>, AppError> {
        let row = sqlx::query_as::<_, PriceListRow>(
            "SELECT id, name, description, is_active, starts_at, ends_at, created_at, updated_at \
             FROM price_lists WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(
        &self,
        is_active: Option<bool>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<PriceList>, AppError> {
        let rows = sqlx::query_as::<_, PriceListRow>(
            "SELECT id, name, description, is_active, starts_at, ends_at, created_at, updated_at \
             FROM price_lists WHERE (? IS NULL OR is_active = ?) \
             ORDER BY name ASC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(is_active)
        .bind(is_active)
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn count(&self, is_active: Option<bool>) -> Result<u64, AppError> {
        let total: i64 = sqlx::query_scalar(
            "SELECT CAST(COUNT(*) AS SIGNED) FROM price_lists WHERE (? IS NULL OR is_active = ?)",
        )
        .bind(is_active)
        .bind(is_active)
        .fetch_one(&self.pool)
        .await?;

        Ok(total as u64)
    }

    async fn create(&self, price_list: &PriceList) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO price_lists (id, name, description, is_active, starts_at, ends_at, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(price_list.id.to_string())
        .bind(&price_list.name)
        .bind(&price_list.description)
        .bind(price_list.is_active)
        .bind(price_list.starts_at.map(ts_to_sql))
        .bind(price_list.ends_at.map(ts_to_sql))
        .bind(ts_to_sql(price_list.created_at))
        .bind(ts_to_sql(price_list.updated_at))
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn update(&self, price_list: &PriceList) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE price_lists SET name = ?, description = ?, is_active = ?, starts_at = ?, ends_at = ?, updated_at = ? WHERE id = ?",
        )
        .bind(&price_list.name)
        .bind(&price_list.description)
        .bind(price_list.is_active)
        .bind(price_list.starts_at.map(ts_to_sql))
        .bind(price_list.ends_at.map(ts_to_sql))
        .bind(ts_to_sql(price_list.updated_at))
        .bind(price_list.id.to_string())
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("daftar harga tidak ditemukan"));
        }

        Ok(())
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let id = id.to_string();

        // Cek keberadaan tanpa filter status: nonaktifkan ulang tetap sukses,
        // dan `NotFound` hanya untuk ID yang tidak ada. Jadi hasilnya tidak
        // bergantung pada hitungan baris yang berubah.
        let ada: Option<String> = sqlx::query_scalar("SELECT id FROM price_lists WHERE id = ?")
            .bind(&id)
            .fetch_optional(&self.pool)
            .await?;
        if ada.is_none() {
            return Err(AppError::not_found("daftar harga tidak ditemukan"));
        }

        sqlx::query(
            "UPDATE price_lists SET is_active = ?, updated_at = CURRENT_TIMESTAMP(6) WHERE id = ?",
        )
        .bind(active)
        .bind(&id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
