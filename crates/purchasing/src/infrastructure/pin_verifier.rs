//! Implementasi [`PinVerifier`] lewat command modul identity.
//!
//! Purchasing tidak menulis atau membaca tabel `users`; semua akses PIN lewat
//! repository milik identity.

use identity::{
    cqrs::commands::verify_pin::{VerifyPinCommand, VerifyPinHandler},
    infrastructure::repositories::pin_repository::SqlxPinRepository,
};
use shared::error::AppError;
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::ports::pin_verifier::PinVerifier;

/// Pemeriksa PIN yang memakai `users.pin_hash` milik modul identity.
pub struct IdentityPinVerifier {
    pool: MySqlPool,
}

impl IdentityPinVerifier {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl PinVerifier for IdentityPinVerifier {
    async fn verify(&self, approver_id: Uuid, pin: &str) -> Result<(), AppError> {
        let pins = SqlxPinRepository::new(self.pool.clone());

        VerifyPinHandler::new(&pins)
            .handle(VerifyPinCommand {
                user_id: approver_id,
                pin: pin.to_string(),
            })
            .await?;

        Ok(())
    }
}
