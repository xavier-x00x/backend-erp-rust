//! Kontrak penyimpanan PIN persetujuan.

use jiff::Timestamp;
use shared::error::AppError;
use uuid::Uuid;

/// Keadaan PIN seorang user, termasuk hitungan percobaan salah.
#[derive(Debug, Clone)]
pub struct PinState {
    pub pin_hash: String,
    /// Jumlah PIN salah sejak percobaan terakhir yang berhasil.
    pub failed_attempts: u32,
    /// PIN ditolak sampai waktu ini; `None` berarti tidak dikunci.
    pub locked_until: Option<Timestamp>,
}

/// Operasi persistence PIN pada tabel `users`.
#[async_trait::async_trait]
pub trait PinRepository: Send + Sync {
    /// Keadaan PIN user yang aktif.
    ///
    /// `None` berarti user tidak ada, nonaktif, atau belum punya PIN. Ketiganya
    /// diperlakukan sama oleh pemanggil agar tidak membocorkan data akun.
    async fn find_pin_state(&self, user_id: Uuid) -> Result<Option<PinState>, AppError>;

    /// Menyimpan hash PIN baru dan mengosongkan hitungan percobaan salah.
    /// `NotFound` bila user tidak ada.
    async fn set_pin_hash(&self, user_id: Uuid, pin_hash: &str) -> Result<(), AppError>;

    /// Menyimpan hasil satu percobaan PIN: hitungan salah dan waktu kunci.
    async fn record_pin_attempt(
        &self,
        user_id: Uuid,
        failed_attempts: u32,
        locked_until: Option<Timestamp>,
    ) -> Result<(), AppError>;
}
