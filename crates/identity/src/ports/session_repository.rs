//! Kontrak penyimpanan sesi login.
//!
//! Yang disimpan hanya `token_hash`; token asli tidak pernah masuk database.

use jiff::Timestamp;
use shared::error::AppError;
use uuid::Uuid;

/// Satu baris `user_sessions` dalam bentuk domain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub id: Uuid,
    pub user_id: Uuid,
    pub token_hash: String,
    pub expires_at: Timestamp,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

/// Operasi persistence sesi.
#[async_trait::async_trait]
pub trait SessionRepository: Send + Sync {
    /// Menyimpan sesi baru; `token_hash` harus unik.
    async fn create(&self, session: &Session) -> Result<(), AppError>;

    /// Mencari sesi dari hash token, dipakai test dan audit.
    async fn find_by_token_hash(&self, token_hash: &str) -> Result<Option<Session>, AppError>;

    /// Menandai `revoked_at`. `false` bila sesi tidak ada atau sudah dicabut.
    async fn revoke_by_token_hash(&self, token_hash: &str) -> Result<bool, AppError>;

    /// Menghapus sesi yang sudah tidak bisa dipakai: dicabut (`revoked_at`
    /// terisi) atau lewat `expires_at`. Mengembalikan jumlah baris terhapus.
    ///
    /// Sesi aktif tidak pernah tersentuh, jadi aman dijalankan saat server hidup.
    async fn purge_inactive(&self) -> Result<u64, AppError>;
}
