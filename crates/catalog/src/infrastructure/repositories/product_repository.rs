//! Implementasi [`ProductRepository`] dengan sqlx dan MySQL.

use shared::{
    error::{AppError, map_foreign_key_violation},
    time_conv::ts_to_sql,
};
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::{
    domain::product::Product,
    infrastructure::models::ProductRow,
    ports::product_repository::{ProductFilter, ProductRepository},
};

/// Repository produk berbasis pool MySQL bersama.
pub struct SqlxProductRepository {
    pool: MySqlPool,
}

impl SqlxProductRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl ProductRepository for SqlxProductRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Product>, AppError> {
        let row = sqlx::query_as::<_, ProductRow>(
            "SELECT id, sku, name, description, category_id, brand_id, price, cost_price, \
             stock_quantity, is_active, is_tracked, created_at, updated_at \
             FROM products WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn find_by_sku(&self, sku: &str) -> Result<Option<Product>, AppError> {
        let row = sqlx::query_as::<_, ProductRow>(
            "SELECT id, sku, name, description, category_id, brand_id, price, cost_price, \
             stock_quantity, is_active, is_tracked, created_at, updated_at \
             FROM products WHERE sku = ? LIMIT 1",
        )
        .bind(sku.trim())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(
        &self,
        filter: &ProductFilter,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Product>, AppError> {
        let category_id = filter.category_id.map(|id| id.to_string());
        let brand_id = filter.brand_id.map(|id| id.to_string());
        let search_pattern = filter
            .search
            .as_ref()
            .map(|value| format!("{}%", value.trim()));

        let rows = sqlx::query_as::<_, ProductRow>(
            "SELECT id, sku, name, description, category_id, brand_id, price, cost_price, \
             stock_quantity, is_active, is_tracked, created_at, updated_at \
             FROM products \
             WHERE (? IS NULL OR category_id = ?) \
               AND (? IS NULL OR brand_id = ?) \
               AND (? IS NULL OR is_active = ?) \
               AND (? IS NULL OR (sku LIKE ? OR name LIKE ?)) \
             ORDER BY name ASC, sku ASC, id ASC \
             LIMIT ? OFFSET ?",
        )
        .bind(category_id.as_deref())
        .bind(category_id.as_deref())
        .bind(brand_id.as_deref())
        .bind(brand_id.as_deref())
        .bind(filter.is_active)
        .bind(filter.is_active)
        .bind(search_pattern.as_deref())
        .bind(search_pattern.as_deref())
        .bind(search_pattern.as_deref())
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn count(&self, filter: &ProductFilter) -> Result<u64, AppError> {
        let category_id = filter.category_id.map(|id| id.to_string());
        let brand_id = filter.brand_id.map(|id| id.to_string());
        let search_pattern = filter
            .search
            .as_ref()
            .map(|value| format!("{}%", value.trim()));

        let total: i64 = sqlx::query_scalar(
            "SELECT CAST(COUNT(*) AS SIGNED) FROM products \
             WHERE (? IS NULL OR category_id = ?) \
               AND (? IS NULL OR brand_id = ?) \
               AND (? IS NULL OR is_active = ?) \
               AND (? IS NULL OR (sku LIKE ? OR name LIKE ?))",
        )
        .bind(category_id.as_deref())
        .bind(category_id.as_deref())
        .bind(brand_id.as_deref())
        .bind(brand_id.as_deref())
        .bind(filter.is_active)
        .bind(filter.is_active)
        .bind(search_pattern.as_deref())
        .bind(search_pattern.as_deref())
        .bind(search_pattern.as_deref())
        .fetch_one(&self.pool)
        .await?;

        Ok(total as u64)
    }

    async fn create(&self, product: &Product) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO products (id, sku, name, description, category_id, brand_id, price, \
             cost_price, stock_quantity, is_active, is_tracked, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(product.id.to_string())
        .bind(&product.sku)
        .bind(&product.name)
        .bind(&product.description)
        .bind(product.category_id.map(|id| id.to_string()))
        .bind(product.brand_id.map(|id| id.to_string()))
        .bind(&product.price)
        .bind(&product.cost_price)
        .bind(product.stock_quantity)
        .bind(product.is_active)
        .bind(product.is_tracked)
        .bind(ts_to_sql(product.created_at))
        .bind(ts_to_sql(product.updated_at))
        .execute(&self.pool)
        .await
        .map_err(|err| {
            if err
                .as_database_error()
                .is_some_and(|db| db.is_unique_violation())
            {
                AppError::conflict("SKU produk sudah dipakai")
            } else {
                map_foreign_key_violation(err, "kategori atau brand tidak ditemukan")
            }
        })?;

        Ok(())
    }

    async fn update(&self, product: &Product) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE products SET sku = ?, name = ?, description = ?, category_id = ?, brand_id = ?, \
             price = ?, cost_price = ?, stock_quantity = ?, is_active = ?, is_tracked = ?, updated_at = ? WHERE id = ?",
        )
        .bind(&product.sku)
        .bind(&product.name)
        .bind(&product.description)
        .bind(product.category_id.map(|id| id.to_string()))
        .bind(product.brand_id.map(|id| id.to_string()))
        .bind(&product.price)
        .bind(&product.cost_price)
        .bind(product.stock_quantity)
        .bind(product.is_active)
        .bind(product.is_tracked)
        .bind(ts_to_sql(product.updated_at))
        .bind(product.id.to_string())
        .execute(&self.pool)
        .await
        .map_err(|err| {
            if err
                .as_database_error()
                .is_some_and(|db| db.is_unique_violation())
            {
                AppError::conflict("SKU produk sudah dipakai")
            } else {
                map_foreign_key_violation(err, "kategori atau brand tidak ditemukan")
            }
        })?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("produk tidak ditemukan"));
        }

        Ok(())
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let id = id.to_string();

        // Cek keberadaan tanpa filter status: nonaktifkan ulang tetap sukses,
        // dan `NotFound` hanya untuk ID yang tidak ada. Jadi hasilnya tidak
        // bergantung pada hitungan baris yang berubah.
        let ada: Option<String> = sqlx::query_scalar("SELECT id FROM products WHERE id = ?")
            .bind(&id)
            .fetch_optional(&self.pool)
            .await?;
        if ada.is_none() {
            return Err(AppError::not_found("produk tidak ditemukan"));
        }

        sqlx::query(
            "UPDATE products SET is_active = ?, updated_at = CURRENT_TIMESTAMP(6) WHERE id = ?",
        )
        .bind(active)
        .bind(&id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
