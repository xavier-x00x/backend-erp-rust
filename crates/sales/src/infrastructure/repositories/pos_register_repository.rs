use crate::domain::pos_register::PosRegister;
use crate::infrastructure::models::PosRegisterRow;
use crate::ports::pos_register_repository::PosRegisterRepository;
use shared::{
    error::{AppError, map_unique_violation},
    time_conv::ts_to_sql,
    uow::UnitOfWork,
};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxPosRegisterRepository {
    pool: MySqlPool,
}

impl SqlxPosRegisterRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl PosRegisterRepository for SqlxPosRegisterRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PosRegister>, AppError> {
        let row = sqlx::query_as::<_, PosRegisterRow>(
            "SELECT id, name, code, status, starting_cash, warehouse_id, store_id, created_at, updated_at \
             FROM pos_registers WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn find_by_code(&self, code: &str) -> Result<Option<PosRegister>, AppError> {
        let row = sqlx::query_as::<_, PosRegisterRow>(
            "SELECT id, name, code, status, starting_cash, warehouse_id, store_id, created_at, updated_at \
             FROM pos_registers WHERE code = ? LIMIT 1",
        )
        .bind(code.trim())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<PosRegister>, AppError> {
        let rows = sqlx::query_as::<_, PosRegisterRow>(
            "SELECT id, name, code, status, starting_cash, warehouse_id, store_id, created_at, updated_at \
             FROM pos_registers ORDER BY name ASC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn create(&self, register: &PosRegister) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO pos_registers (id, name, code, status, starting_cash, warehouse_id, store_id, \
             created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(register.id.to_string())
        .bind(&register.name)
        .bind(&register.code)
        .bind(register.status.as_str())
        .bind(&register.starting_cash)
        .bind(register.warehouse_id.to_string())
        .bind(register.store_id.map(|value| value.to_string()))
        .bind(ts_to_sql(register.created_at))
        .bind(ts_to_sql(register.updated_at))
        .execute(&self.pool)
        .await
        .map_err(|err| map_unique_violation(err, "kode register sudah dipakai"))?;

        Ok(())
    }

    async fn update(&self, register: &PosRegister) -> Result<(), AppError> {
        sqlx::query(
            "UPDATE pos_registers SET name = ?, code = ?, status = ?, starting_cash = ?, \
             warehouse_id = ?, store_id = ?, updated_at = ? WHERE id = ?",
        )
        .bind(&register.name)
        .bind(&register.code)
        .bind(register.status.as_str())
        .bind(&register.starting_cash)
        .bind(register.warehouse_id.to_string())
        .bind(register.store_id.map(|value| value.to_string()))
        .bind(ts_to_sql(register.updated_at))
        .bind(register.id.to_string())
        .execute(&self.pool)
        .await
        .map_err(|err| map_unique_violation(err, "kode register sudah dipakai"))?;

        // Pemanggil sudah memuat baris lewat `find_by_id`, jadi 0 baris berubah
        // bukan tanda "tidak ditemukan". Nilai yang sama tetap sukses.
        Ok(())
    }

    async fn find_by_id_for_update(
        &self,
        uow: &mut UnitOfWork<'_>,
        id: Uuid,
    ) -> Result<Option<PosRegister>, AppError> {
        let row = sqlx::query_as::<_, PosRegisterRow>(
            "SELECT id, name, code, status, starting_cash, warehouse_id, store_id, created_at, updated_at \
             FROM pos_registers WHERE id = ? FOR UPDATE",
        )
        .bind(id.to_string())
        .fetch_optional(uow.conn())
        .await?;

        row.map(TryInto::try_into).transpose()
    }
}
