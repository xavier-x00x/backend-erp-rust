//! Implementasi [`SessionRepository`] dengan sqlx dan MySQL.

use shared::{error::AppError, time_conv::ts_to_sql};
use sqlx::MySqlPool;

use crate::{
    infrastructure::models::SessionRow,
    ports::session_repository::{Session, SessionRepository},
};

/// Repository sesi berbasis pool MySQL bersama.
pub struct SqlxSessionRepository {
    pool: MySqlPool,
}

impl SqlxSessionRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl SessionRepository for SqlxSessionRepository {
    async fn create(&self, session: &Session) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO user_sessions (id, user_id, token_hash, expires_at, revoked_at, \
             created_at) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(session.id.to_string())
        .bind(session.user_id.to_string())
        .bind(&session.token_hash)
        .bind(ts_to_sql(session.expires_at))
        .bind(session.revoked_at.map(ts_to_sql))
        .bind(ts_to_sql(session.created_at))
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn find_by_token_hash(&self, token_hash: &str) -> Result<Option<Session>, AppError> {
        let row = sqlx::query_as::<_, SessionRow>(
            "SELECT id, user_id, token_hash, expires_at, revoked_at, created_at \
             FROM user_sessions WHERE token_hash = ? LIMIT 1",
        )
        .bind(token_hash)
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn revoke_by_token_hash(&self, token_hash: &str) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE user_sessions SET revoked_at = CURRENT_TIMESTAMP(6) \
             WHERE token_hash = ? AND revoked_at IS NULL",
        )
        .bind(token_hash)
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn purge_inactive(&self) -> Result<u64, AppError> {
        let result = sqlx::query(
            "DELETE FROM user_sessions \
             WHERE revoked_at IS NOT NULL OR expires_at <= CURRENT_TIMESTAMP(6)",
        )
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected())
    }
}
