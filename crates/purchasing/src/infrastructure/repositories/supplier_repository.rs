//! Implementasi [`SupplierRepository`] dengan sqlx dan MySQL.

use crate::{
    domain::supplier::Supplier, infrastructure::models::SupplierRow,
    ports::supplier_repository::SupplierRepository,
};
use shared::{
    error::{AppError, map_unique_violation},
    time_conv::ts_to_sql,
};
use sqlx::MySqlPool;
use uuid::Uuid;

/// Repository supplier berbasis pool MySQL bersama.
pub struct SqlxSupplierRepository {
    pool: MySqlPool,
}

impl SqlxSupplierRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl SupplierRepository for SqlxSupplierRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Supplier>, AppError> {
        let row = sqlx::query_as::<_, SupplierRow>(
            "SELECT id, code, name, contact_person, email, phone, address, is_active, \
             created_at, updated_at FROM suppliers WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Supplier>, AppError> {
        let rows = sqlx::query_as::<_, SupplierRow>(
            "SELECT id, code, name, contact_person, email, phone, address, is_active, \
             created_at, updated_at FROM suppliers ORDER BY name ASC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn create(&self, supplier: &Supplier) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO suppliers (id, code, name, contact_person, email, phone, address, \
             is_active, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(supplier.id.to_string())
        .bind(&supplier.code)
        .bind(&supplier.name)
        .bind(&supplier.contact_person)
        .bind(&supplier.email)
        .bind(&supplier.phone)
        .bind(&supplier.address)
        .bind(supplier.is_active)
        .bind(ts_to_sql(supplier.created_at))
        .bind(ts_to_sql(supplier.updated_at))
        .execute(&self.pool)
        .await
        .map_err(|err| map_unique_violation(err, "kode supplier sudah dipakai"))?;

        Ok(())
    }

    async fn update(&self, supplier: &Supplier) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE suppliers SET code = ?, name = ?, contact_person = ?, email = ?, phone = ?, \
             address = ?, is_active = ?, updated_at = ? WHERE id = ?",
        )
        .bind(&supplier.code)
        .bind(&supplier.name)
        .bind(&supplier.contact_person)
        .bind(&supplier.email)
        .bind(&supplier.phone)
        .bind(&supplier.address)
        .bind(supplier.is_active)
        .bind(ts_to_sql(supplier.updated_at))
        .bind(supplier.id.to_string())
        .execute(&self.pool)
        .await
        .map_err(|err| map_unique_violation(err, "kode supplier sudah dipakai"))?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("supplier tidak ditemukan"));
        }

        Ok(())
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let id = id.to_string();

        // Cek keberadaan tanpa filter status: nonaktifkan ulang tetap sukses,
        // dan `NotFound` hanya untuk ID yang tidak ada. Jadi hasilnya tidak
        // bergantung pada hitungan baris yang berubah.
        let ada: Option<String> = sqlx::query_scalar("SELECT id FROM suppliers WHERE id = ?")
            .bind(&id)
            .fetch_optional(&self.pool)
            .await?;
        if ada.is_none() {
            return Err(AppError::not_found("supplier tidak ditemukan"));
        }

        sqlx::query(
            "UPDATE suppliers SET is_active = ?, updated_at = CURRENT_TIMESTAMP(6) WHERE id = ?",
        )
        .bind(active)
        .bind(&id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
