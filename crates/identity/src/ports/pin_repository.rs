//! Kontrak penyimpanan PIN persetujuan.

use shared::error::AppError;
use uuid::Uuid;

/// Operasi persistence PIN pada tabel `users`.
#[async_trait::async_trait]
pub trait PinRepository: Send + Sync {
    /// Hash PIN user yang aktif.
    ///
    /// `None` berarti user tidak ada, nonaktif, atau belum punya PIN. Ketiganya
    /// diperlakukan sama oleh pemanggil agar tidak membocorkan data akun.
    async fn find_pin_hash(&self, user_id: Uuid) -> Result<Option<String>, AppError>;

    /// Menyimpan hash PIN baru. `NotFound` bila user tidak ada.
    async fn set_pin_hash(&self, user_id: Uuid, pin_hash: &str) -> Result<(), AppError>;
}
