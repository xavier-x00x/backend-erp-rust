use crate::domain::payment_method::PaymentMethod;
use crate::infrastructure::models::PaymentMethodRow;
use crate::ports::payment_method_repository::PaymentMethodRepository;
use shared::{
    error::{AppError, map_unique_violation},
    time_conv::ts_to_sql,
};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxPaymentMethodRepository {
    pool: MySqlPool,
}
impl SqlxPaymentMethodRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl PaymentMethodRepository for SqlxPaymentMethodRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PaymentMethod>, AppError> {
        let row = sqlx::query_as::<_, PaymentMethodRow>(
            "SELECT id, code, name, description, is_active, created_at, updated_at FROM payment_methods WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;
        row.map(TryInto::try_into).transpose()
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<PaymentMethod>, AppError> {
        let rows = sqlx::query_as::<_, PaymentMethodRow>(
            "SELECT id, code, name, description, is_active, created_at, updated_at FROM payment_methods ORDER BY code ASC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }
    async fn create(&self, item: &PaymentMethod) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO payment_methods (id, code, name, description, is_active, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(item.id.to_string())
        .bind(&item.code)
        .bind(&item.name)
        .bind(&item.description)
        .bind(item.is_active)
        .bind(ts_to_sql(item.created_at))
        .bind(ts_to_sql(item.updated_at))
        .execute(&self.pool)
        .await
        .map_err(|err| map_unique_violation(err, "kode metode pembayaran sudah dipakai"))?;
        Ok(())
    }

    async fn update(&self, item: &PaymentMethod) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE payment_methods SET code = ?, name = ?, description = ?, is_active = ?, \
             updated_at = ? WHERE id = ?",
        )
        .bind(&item.code)
        .bind(&item.name)
        .bind(&item.description)
        .bind(item.is_active)
        .bind(ts_to_sql(item.updated_at))
        .bind(item.id.to_string())
        .execute(&self.pool)
        .await
        .map_err(|err| map_unique_violation(err, "kode metode pembayaran sudah dipakai"))?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("metode pembayaran tidak ditemukan"));
        }

        Ok(())
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let id = id.to_string();

        // Cek keberadaan tanpa filter status: nonaktifkan ulang tetap sukses,
        // dan `NotFound` hanya untuk ID yang tidak ada. Jadi hasilnya tidak
        // bergantung pada hitungan baris yang berubah.
        let ada: Option<String> =
            sqlx::query_scalar("SELECT id FROM payment_methods WHERE id = ?")
                .bind(&id)
                .fetch_optional(&self.pool)
                .await?;
        if ada.is_none() {
            return Err(AppError::not_found("metode pembayaran tidak ditemukan"));
        }

        sqlx::query(
            "UPDATE payment_methods SET is_active = ?, updated_at = CURRENT_TIMESTAMP(6) \
             WHERE id = ?",
        )
        .bind(active)
        .bind(&id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
