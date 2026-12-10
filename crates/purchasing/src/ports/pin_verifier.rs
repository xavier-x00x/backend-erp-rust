//! Kontrak verifikasi PIN persetujuan.
//!
//! Purchasing tidak membaca tabel identity. PIN diperiksa modul identity lewat
//! port ini, dan implementasinya ada di lapisan infrastructure.

use shared::error::AppError;
use uuid::Uuid;

/// Pemeriksa PIN milik satu user.
#[async_trait::async_trait]
pub trait PinVerifier: Send + Sync {
    /// `Ok(())` bila PIN cocok; `401` bila PIN salah, belum diatur, atau user
    /// nonaktif.
    async fn verify(&self, approver_id: Uuid, pin: &str) -> Result<(), AppError>;
}
