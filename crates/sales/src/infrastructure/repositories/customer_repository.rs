use crate::domain::customer::Customer;
use crate::infrastructure::models::CustomerRow;
use crate::ports::customer_repository::CustomerRepository;
use shared::{
    error::{AppError, map_unique_violation},
    time_conv::ts_to_sql,
};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxCustomerRepository {
    pool: MySqlPool,
}

impl SqlxCustomerRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl CustomerRepository for SqlxCustomerRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Customer>, AppError> {
        let row = sqlx::query_as::<_, CustomerRow>(
            "SELECT id, code, name, email, phone, address, tax_id, is_active, created_at, \
             updated_at FROM customers WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn find_by_code(&self, code: &str) -> Result<Option<Customer>, AppError> {
        let row = sqlx::query_as::<_, CustomerRow>(
            "SELECT id, code, name, email, phone, address, tax_id, is_active, created_at, \
             updated_at FROM customers WHERE code = ? LIMIT 1",
        )
        .bind(code.trim())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(
        &self,
        search: Option<&str>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Customer>, AppError> {
        let search = search.map(str::trim).filter(|value| !value.is_empty());
        let rows = sqlx::query_as::<_, CustomerRow>(
            "SELECT id, code, name, email, phone, address, tax_id, is_active, created_at, \
             updated_at FROM customers \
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

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn create(&self, customer: &Customer) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO customers (id, code, name, email, phone, address, tax_id, is_active, \
             created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(customer.id.to_string())
        .bind(&customer.code)
        .bind(&customer.name)
        .bind(&customer.email)
        .bind(&customer.phone)
        .bind(&customer.address)
        .bind(&customer.tax_id)
        .bind(customer.is_active)
        .bind(ts_to_sql(customer.created_at))
        .bind(ts_to_sql(customer.updated_at))
        .execute(&self.pool)
        .await
        .map_err(|err| map_unique_violation(err, "kode customer sudah dipakai"))?;

        Ok(())
    }

    async fn update(&self, customer: &Customer) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE customers SET code = ?, name = ?, email = ?, phone = ?, address = ?, \
             tax_id = ?, is_active = ?, updated_at = ? WHERE id = ?",
        )
        .bind(&customer.code)
        .bind(&customer.name)
        .bind(&customer.email)
        .bind(&customer.phone)
        .bind(&customer.address)
        .bind(&customer.tax_id)
        .bind(customer.is_active)
        .bind(ts_to_sql(customer.updated_at))
        .bind(customer.id.to_string())
        .execute(&self.pool)
        .await
        .map_err(|err| map_unique_violation(err, "kode customer sudah dipakai"))?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("customer tidak ditemukan"));
        }

        Ok(())
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let id = id.to_string();

        // Cek keberadaan tanpa filter status: nonaktifkan ulang tetap sukses,
        // dan `NotFound` hanya untuk ID yang tidak ada. Jadi hasilnya tidak
        // bergantung pada hitungan baris yang berubah.
        let ada: Option<String> = sqlx::query_scalar("SELECT id FROM customers WHERE id = ?")
            .bind(&id)
            .fetch_optional(&self.pool)
            .await?;
        if ada.is_none() {
            return Err(AppError::not_found("customer tidak ditemukan"));
        }

        sqlx::query(
            "UPDATE customers SET is_active = ?, updated_at = CURRENT_TIMESTAMP(6) WHERE id = ?",
        )
        .bind(active)
        .bind(&id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
