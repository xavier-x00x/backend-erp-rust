//! Implementasi [`ProductSupplierRepository`] dengan sqlx dan MySQL.

use crate::{
    domain::product_supplier::ProductSupplier, infrastructure::models::ProductSupplierRow,
    ports::product_supplier_repository::ProductSupplierRepository,
};
use shared::{
    error::{AppError, map_write_violation},
    time_conv::ts_to_sql,
};
use sqlx::MySqlPool;
use uuid::Uuid;

/// Repository hubungan produk-supplier berbasis pool MySQL bersama.
pub struct SqlxProductSupplierRepository {
    pool: MySqlPool,
}

impl SqlxProductSupplierRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl ProductSupplierRepository for SqlxProductSupplierRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ProductSupplier>, AppError> {
        let row = sqlx::query_as::<_, ProductSupplierRow>(
            "SELECT id, product_id, supplier_id, lead_time_days, min_order_quantity, \
             average_daily_sales, safety_stock_quantity, max_stock_quantity, \
             preferred_price, is_active, created_at, updated_at \
             FROM product_suppliers WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(
        &self,
        product_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<ProductSupplier>, AppError> {
        let product_id = product_id.map(|id| id.to_string());

        let rows = sqlx::query_as::<_, ProductSupplierRow>(
            "SELECT id, product_id, supplier_id, lead_time_days, min_order_quantity, \
             average_daily_sales, safety_stock_quantity, max_stock_quantity, \
             preferred_price, is_active, created_at, updated_at \
             FROM product_suppliers \
             WHERE (? IS NULL OR product_id = ?) \
             ORDER BY created_at ASC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(product_id.as_deref())
        .bind(product_id.as_deref())
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn create(&self, item: &ProductSupplier) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO product_suppliers (id, product_id, supplier_id, lead_time_days, \
             min_order_quantity, preferred_price, is_active, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(item.id.to_string())
        .bind(item.product_id.to_string())
        .bind(item.supplier_id.to_string())
        .bind(item.lead_time_days)
        .bind(item.min_order_quantity)
        .bind(item.preferred_price.clone())
        .bind(item.is_active)
        .bind(ts_to_sql(item.created_at))
        .bind(ts_to_sql(item.updated_at))
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_write_violation(
                err,
                "produk dan supplier itu sudah terhubung",
                "produk atau supplier tidak ditemukan",
            )
        })?;

        Ok(())
    }

    async fn update(&self, item: &ProductSupplier) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE product_suppliers SET product_id = ?, supplier_id = ?, lead_time_days = ?, \
             min_order_quantity = ?, preferred_price = ?, is_active = ?, updated_at = ? \
             WHERE id = ?",
        )
        .bind(item.product_id.to_string())
        .bind(item.supplier_id.to_string())
        .bind(item.lead_time_days)
        .bind(item.min_order_quantity)
        .bind(item.preferred_price.clone())
        .bind(item.is_active)
        .bind(ts_to_sql(item.updated_at))
        .bind(item.id.to_string())
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_write_violation(
                err,
                "produk dan supplier itu sudah terhubung",
                "produk atau supplier tidak ditemukan",
            )
        })?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found(
                "hubungan produk-supplier tidak ditemukan",
            ));
        }

        Ok(())
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let id = id.to_string();

        // Cek keberadaan tanpa filter status: nonaktifkan ulang tetap sukses,
        // dan `NotFound` hanya untuk ID yang tidak ada. Jadi hasilnya tidak
        // bergantung pada hitungan baris yang berubah.
        let ada: Option<String> =
            sqlx::query_scalar("SELECT id FROM product_suppliers WHERE id = ?")
                .bind(&id)
                .fetch_optional(&self.pool)
                .await?;
        if ada.is_none() {
            return Err(AppError::not_found(
                "hubungan produk-supplier tidak ditemukan",
            ));
        }

        sqlx::query(
            "UPDATE product_suppliers SET is_active = ?, updated_at = CURRENT_TIMESTAMP(6) \
             WHERE id = ?",
        )
        .bind(active)
        .bind(&id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
