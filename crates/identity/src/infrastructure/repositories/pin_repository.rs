//! Implementasi [`PinRepository`] dengan sqlx dan MySQL.
//!
//! Hanya kolom `pin_hash` yang dibaca, sehingga `UserRow` tidak perlu berubah.

use shared::error::AppError;
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::ports::pin_repository::PinRepository;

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
    async fn find_pin_hash(&self, user_id: Uuid) -> Result<Option<String>, AppError> {
        let pin_hash = sqlx::query_scalar::<_, Option<String>>(
            "SELECT pin_hash FROM users WHERE id = ? AND is_active = TRUE LIMIT 1",
        )
        .bind(user_id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        Ok(pin_hash.flatten())
    }

    async fn set_pin_hash(&self, user_id: Uuid, pin_hash: &str) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE users SET pin_hash = ?, updated_at = CURRENT_TIMESTAMP(6) WHERE id = ?",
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
}
