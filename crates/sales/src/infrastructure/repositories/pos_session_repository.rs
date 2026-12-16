use crate::domain::pos_session::{PosSession, PosSessionStatus};
use crate::infrastructure::models::PosSessionRow;
use crate::ports::pos_session_repository::PosSessionRepository;
use bigdecimal::BigDecimal;
use shared::{
    error::{AppError, map_foreign_key_violation},
    time_conv::ts_to_sql,
    uow::UnitOfWork,
};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxPosSessionRepository {
    pool: MySqlPool,
}

impl SqlxPosSessionRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl PosSessionRepository for SqlxPosSessionRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PosSession>, AppError> {
        let row = sqlx::query_as::<_, PosSessionRow>(
            "SELECT id, pos_register_id, warehouse_id, store_id, user_id, start_time, end_time, start_cash, \
             expected_cash, end_cash, cash_difference, status, z_report_generated, created_at \
             FROM pos_sessions WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn find_open_by_register(
        &self,
        uow: &mut UnitOfWork<'_>,
        register_id: Uuid,
    ) -> Result<Option<PosSession>, AppError> {
        let row = sqlx::query_as::<_, PosSessionRow>(
            "SELECT id, pos_register_id, warehouse_id, store_id, user_id, start_time, end_time, start_cash, \
             expected_cash, end_cash, cash_difference, status, z_report_generated, created_at \
             FROM pos_sessions WHERE pos_register_id = ? AND status = ? \
             ORDER BY start_time DESC LIMIT 1",
        )
        .bind(register_id.to_string())
        .bind(PosSessionStatus::Open.as_str())
        .fetch_optional(uow.conn())
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<PosSession>, AppError> {
        let rows = sqlx::query_as::<_, PosSessionRow>(
            "SELECT id, pos_register_id, warehouse_id, store_id, user_id, start_time, end_time, start_cash, \
             expected_cash, end_cash, cash_difference, status, z_report_generated, created_at \
             FROM pos_sessions ORDER BY start_time DESC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn create(&self, uow: &mut UnitOfWork<'_>, session: &PosSession) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO pos_sessions (id, pos_register_id, warehouse_id, store_id, user_id, start_time, end_time, \
             start_cash, expected_cash, end_cash, cash_difference, status, z_report_generated, \
             created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(session.id.to_string())
        .bind(session.pos_register_id.to_string())
        .bind(session.warehouse_id.to_string())
        .bind(session.store_id.map(|value| value.to_string()))
        .bind(session.user_id.to_string())
        .bind(ts_to_sql(session.start_time))
        .bind(session.end_time.map(ts_to_sql))
        .bind(&session.start_cash)
        .bind(&session.expected_cash)
        .bind(&session.end_cash)
        .bind(&session.cash_difference)
        .bind(session.status.as_str())
        .bind(session.z_report_generated)
        .bind(ts_to_sql(session.created_at))
        .execute(uow.conn())
        .await
        .map_err(|err| map_foreign_key_violation(err, "register atau user tidak ditemukan"))?;

        Ok(())
    }

    async fn find_by_id_for_update(
        &self,
        uow: &mut UnitOfWork<'_>,
        id: Uuid,
    ) -> Result<Option<PosSession>, AppError> {
        let row = sqlx::query_as::<_, PosSessionRow>(
            "SELECT id, pos_register_id, warehouse_id, store_id, user_id, start_time, end_time, start_cash, \
             expected_cash, end_cash, cash_difference, status, z_report_generated, created_at \
             FROM pos_sessions WHERE id = ? FOR UPDATE",
        )
        .bind(id.to_string())
        .fetch_optional(uow.conn())
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn update(&self, uow: &mut UnitOfWork<'_>, session: &PosSession) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE pos_sessions SET end_time = ?, expected_cash = ?, end_cash = ?, \
             cash_difference = ?, status = ?, z_report_generated = ? WHERE id = ?",
        )
        .bind(session.end_time.map(ts_to_sql))
        .bind(&session.expected_cash)
        .bind(&session.end_cash)
        .bind(&session.cash_difference)
        .bind(session.status.as_str())
        .bind(session.z_report_generated)
        .bind(session.id.to_string())
        .execute(uow.conn())
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("sesi tidak ditemukan"));
        }

        Ok(())
    }

    async fn add_expected_cash(
        &self,
        uow: &mut UnitOfWork<'_>,
        id: Uuid,
        amount: &BigDecimal,
    ) -> Result<(), AppError> {
        // Penambahan atomik: dua invoice tunai bersamaan tidak saling menimpa.
        let result = sqlx::query(
            "UPDATE pos_sessions SET expected_cash = expected_cash + ? \
             WHERE id = ? AND status = ?",
        )
        .bind(amount)
        .bind(id.to_string())
        .bind(PosSessionStatus::Open.as_str())
        .execute(uow.conn())
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::conflict("sesi sudah ditutup"));
        }

        Ok(())
    }

    async fn subtract_expected_cash(
        &self,
        uow: &mut UnitOfWork<'_>,
        id: Uuid,
        amount: &BigDecimal,
    ) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE pos_sessions SET expected_cash = expected_cash - ? \
             WHERE id = ? AND status = ?",
        )
        .bind(amount)
        .bind(id.to_string())
        .bind(PosSessionStatus::Open.as_str())
        .execute(uow.conn())
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::conflict("sesi sudah ditutup"));
        }

        Ok(())
    }
}
