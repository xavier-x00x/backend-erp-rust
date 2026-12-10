//! Implementasi [`PinRepository`] dengan sqlx dan MySQL.
//!
//! Hanya kolom PIN yang dibaca, sehingga `UserRow` tidak perlu berubah.

use jiff::Timestamp;
use shared::{
    error::AppError,
    time_conv::{sql_to_ts, ts_to_sql},
};
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::{
    infrastructure::models::PinRow,
    ports::pin_repository::{PinRepository, PinState},
};

/// Repository PIN berbasis pool MySQL bersama.
pub struct SqlxPinRepository {
    pool: MySqlPool,
}

impl SqlxPinRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl PinRepository for SqlxPinRepository {
    async fn find_pin_state(&self, user_id: Uuid) -> Result<Option<PinState>, AppError> {
        let row = sqlx::query_as::<_, PinRow>(
            "SELECT pin_hash, pin_failed_attempts, pin_locked_until FROM users \
             WHERE id = ? AND is_active = TRUE LIMIT 1",
        )
        .bind(user_id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        let Some(row) = row else {
            return Ok(None);
        };

        let Some(pin_hash) = row.pin_hash else {
            return Ok(None);
        };

        Ok(Some(PinState {
            pin_hash,
            failed_attempts: row.pin_failed_attempts.max(0) as u32,
            locked_until: row.pin_locked_until.map(sql_to_ts).transpose()?,
        }))
    }

    async fn set_pin_hash(&self, user_id: Uuid, pin_hash: &str) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE users SET pin_hash = ?, pin_failed_attempts = 0, pin_locked_until = NULL, \
             updated_at = CURRENT_TIMESTAMP(6) WHERE id = ?",
        )
        .bind(pin_hash)
        .bind(user_id.to_string())
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("user tidak ditemukan"));
        }

        Ok(())
    }

    async fn record_pin_attempt(
        &self,
        user_id: Uuid,
        failed_attempts: u32,
        locked_until: Option<Timestamp>,
    ) -> Result<(), AppError> {
        sqlx::query(
            "UPDATE users SET pin_failed_attempts = ?, pin_locked_until = ?, \
             updated_at = CURRENT_TIMESTAMP(6) WHERE id = ?",
        )
        .bind(failed_attempts as i32)
        .bind(locked_until.map(ts_to_sql))
        .bind(user_id.to_string())
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
