use crate::domain::promotion::{Promotion, PromotionType};
use crate::infrastructure::models::PromotionRow;
use crate::ports::PromotionRepository;
use shared::{
    error::{AppError, map_unique_violation},
    time_conv::{sql_to_ts, ts_to_sql},
    uow::UnitOfWork,
};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxPromotionRepository {
    pool: MySqlPool,
}

impl SqlxPromotionRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    async fn load_product_ids(&self, promotion_id: Uuid) -> Result<Vec<Uuid>, AppError> {
        let rows: Vec<String> = sqlx::query_scalar(
            "SELECT product_id FROM promotions_products WHERE promotion_id = ? ORDER BY product_id ASC",
        )
        .bind(promotion_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter()
            .map(|value| {
                Uuid::parse_str(&value).map_err(|_| {
                    AppError::Internal(anyhow::anyhow!("product_id promo tidak valid"))
                })
            })
            .collect()
    }

    async fn to_promotion(&self, row: PromotionRow) -> Result<Promotion, AppError> {
        let id = Uuid::parse_str(&row.id)
            .map_err(|_| AppError::Internal(anyhow::anyhow!("id promo tidak valid")))?;
        let promotion_type = PromotionType::parse(&row.r#type)
            .map_err(|_| AppError::Internal(anyhow::anyhow!("tipe promo tidak dikenal")))?;
        let product_ids = self.load_product_ids(id).await?;

        Ok(Promotion {
            id,
            code: row.code,
            name: row.name,
            description: row.description,
            promotion_type,
            value: row.value,
            start_date: sql_to_ts(row.start_date)?,
            end_date: sql_to_ts(row.end_date)?,
            is_active: row.is_active,
            usage_limit: row.usage_limit,
            times_used: row.times_used,
            limit_per_customer: row.limit_per_customer,
            product_ids,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

#[async_trait::async_trait]
impl PromotionRepository for SqlxPromotionRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Promotion>, AppError> {
        let row = sqlx::query_as::<_, PromotionRow>(
            "SELECT id, code, name, description, type, value, start_date, end_date, is_active, \
             usage_limit, times_used, limit_per_customer, created_at, updated_at FROM promotions WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(row) => Ok(Some(self.to_promotion(row).await?)),
            None => Ok(None),
        }
    }

    async fn find_by_code(&self, code: &str) -> Result<Option<Promotion>, AppError> {
        let row = sqlx::query_as::<_, PromotionRow>(
            "SELECT id, code, name, description, type, value, start_date, end_date, is_active, \
             usage_limit, times_used, limit_per_customer, created_at, updated_at FROM promotions WHERE code = ? LIMIT 1",
        )
        .bind(code.trim())
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(row) => Ok(Some(self.to_promotion(row).await?)),
            None => Ok(None),
        }
    }

    async fn list(
        &self,
        search: Option<&str>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Promotion>, AppError> {
        let search = search.map(str::trim).filter(|value| !value.is_empty());
        let rows = sqlx::query_as::<_, PromotionRow>(
            "SELECT id, code, name, description, type, value, start_date, end_date, is_active, \
             usage_limit, times_used, limit_per_customer, created_at, updated_at FROM promotions \
             WHERE (? IS NULL OR code LIKE CONCAT(?, '%') OR name LIKE CONCAT(?, '%')) \
             ORDER BY name ASC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(search)
        .bind(search)
        .bind(search)
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        let mut result = Vec::with_capacity(rows.len());
        for row in rows {
            result.push(self.to_promotion(row).await?);
        }
        Ok(result)
    }

    async fn create(&self, promotion: &Promotion) -> Result<(), AppError> {
        let mut tx = self.pool.begin().await?;

        sqlx::query(
            "INSERT INTO promotions (id, code, name, description, type, value, start_date, \
             end_date, is_active, usage_limit, times_used, limit_per_customer, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(promotion.id.to_string())
        .bind(&promotion.code)
        .bind(&promotion.name)
        .bind(&promotion.description)
        .bind(promotion.promotion_type.as_str())
        .bind(&promotion.value)
        .bind(ts_to_sql(promotion.start_date))
        .bind(ts_to_sql(promotion.end_date))
        .bind(promotion.is_active)
        .bind(promotion.usage_limit)
        .bind(promotion.times_used)
        .bind(promotion.limit_per_customer)
        .bind(ts_to_sql(promotion.created_at))
        .bind(ts_to_sql(promotion.updated_at))
        .execute(&mut *tx)
        .await
        .map_err(|err| map_unique_violation(err, "kode promo sudah dipakai"))?;

        for product_id in &promotion.product_ids {
            sqlx::query("INSERT INTO promotions_products (promotion_id, product_id) VALUES (?, ?)")
                .bind(promotion.id.to_string())
                .bind(product_id.to_string())
                .execute(&mut *tx)
                .await
                .map_err(|err| {
                    shared::error::map_foreign_key_violation(err, "produk tidak ditemukan")
                })?;
        }

        tx.commit().await?;

        Ok(())
    }

    async fn update(
        &self,
        uow: &mut UnitOfWork<'_>,
        promotion: &Promotion,
    ) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE promotions SET code = ?, name = ?, description = ?, type = ?, value = ?, \
             start_date = ?, end_date = ?, is_active = ?, usage_limit = ?, times_used = ?, \
             updated_at = ? WHERE id = ?",
        )
        .bind(&promotion.code)
        .bind(&promotion.name)
        .bind(&promotion.description)
        .bind(promotion.promotion_type.as_str())
        .bind(&promotion.value)
        .bind(ts_to_sql(promotion.start_date))
        .bind(ts_to_sql(promotion.end_date))
        .bind(promotion.is_active)
        .bind(promotion.usage_limit)
        .bind(promotion.times_used)
        .bind(ts_to_sql(promotion.updated_at))
        .bind(promotion.id.to_string())
        .execute(uow.conn())
        .await
        .map_err(|err| map_unique_violation(err, "kode promo sudah dipakai"))?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("promo tidak ditemukan"));
        }

        sqlx::query("DELETE FROM promotions_products WHERE promotion_id = ?")
            .bind(promotion.id.to_string())
            .execute(uow.conn())
            .await?;

        for product_id in &promotion.product_ids {
            sqlx::query("INSERT INTO promotions_products (promotion_id, product_id) VALUES (?, ?)")
                .bind(promotion.id.to_string())
                .bind(product_id.to_string())
                .execute(uow.conn())
                .await
                .map_err(|err| {
                    shared::error::map_foreign_key_violation(err, "produk tidak ditemukan")
                })?;
        }

        Ok(())
    }


    async fn increment_times_used(
        &self,
        uow: &mut UnitOfWork<'_>,
        id: Uuid,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE promotions SET times_used = times_used + 1, updated_at = NOW() \n             WHERE id = ? AND (usage_limit IS NULL OR times_used < usage_limit)",
        )
        .bind(id.to_string())
        .execute(uow.conn())
        .await?;
        Ok(result.rows_affected() > 0)
    }

    async fn lock(
        &self,
        uow: &mut UnitOfWork<'_>,
        id: Uuid,
    ) -> Result<(), AppError> {
        let _ = sqlx::query_scalar::<_, String>(
            "SELECT id FROM promotions WHERE id = ? FOR UPDATE",
        )
        .bind(id.to_string())
        .fetch_optional(uow.conn())
        .await?;
        Ok(())
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let id = id.to_string();

        // Cek keberadaan tanpa filter status: nonaktifkan ulang tetap sukses,
        // dan `NotFound` hanya untuk ID yang tidak ada. Jadi hasilnya tidak
        // bergantung pada hitungan baris yang berubah.
        let ada: Option<String> = sqlx::query_scalar("SELECT id FROM promotions WHERE id = ?")
            .bind(&id)
            .fetch_optional(&self.pool)
            .await?;
        if ada.is_none() {
            return Err(AppError::not_found("promo tidak ditemukan"));
        }

        sqlx::query(
            "UPDATE promotions SET is_active = ?, updated_at = CURRENT_TIMESTAMP(6) WHERE id = ?",
        )
        .bind(active)
        .bind(&id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
