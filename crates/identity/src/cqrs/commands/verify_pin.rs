//! Command memverifikasi PIN user.
//!
//! Modul lain memakai command ini lewat port `PinVerifier` untuk menyetujui
//! tindakan istimewa tanpa membaca tabel `users` sendiri.
//!
//! Karena PIN hanya 6 angka, PIN salah dibatasi: setelah
//! [`PIN_MAX_ATTEMPTS`] kali, PIN user itu dikunci selama [`PIN_LOCK_SECONDS`]
//! detik, termasuk untuk PIN yang benar.

use jiff::{SignedDuration, Timestamp};
use shared::{error::AppError, password::verify_password};
use uuid::Uuid;

use crate::{
    domain::pin::{PIN_LOCK_SECONDS, PIN_MAX_ATTEMPTS, ensure_pin},
    ports::pin_repository::{PinRepository, PinState},
};

/// Pesan gagal yang sama untuk PIN salah, belum diatur, dan user nonaktif.
pub const PIN_FAILED: &str = "PIN salah atau belum diatur";

/// Pesan saat PIN dikunci karena percobaan salah berulang.
pub const PIN_LOCKED: &str = "PIN terkunci sementara karena terlalu banyak percobaan";

/// Niat memverifikasi PIN milik satu user.
pub struct VerifyPinCommand {
    pub user_id: Uuid,
    pub pin: String,
}

/// Penanganan command verifikasi PIN.
pub struct VerifyPinHandler<'a> {
    pins: &'a dyn PinRepository,
}

impl<'a> VerifyPinHandler<'a> {
    pub fn new(pins: &'a dyn PinRepository) -> Self {
        Self { pins }
    }

    /// Mengembalikan id user bila PIN cocok.
    ///
    /// Bentuk PIN yang salah dijawab `401`, bukan `422`, agar tidak menjadi
    /// cara menebak aturan PIN yang tersimpan. PIN yang sedang dikunci dijawab
    /// `429` sebelum PIN diperiksa.
    pub async fn handle(&self, cmd: VerifyPinCommand) -> Result<Uuid, AppError> {
        let state = self
            .pins
            .find_pin_state(cmd.user_id)
            .await?
            .ok_or_else(|| AppError::unauthorized(PIN_FAILED))?;

        if state
            .locked_until
            .is_some_and(|until| until > Timestamp::now())
        {
            return Err(AppError::rate_limited(PIN_LOCKED));
        }

        ensure_pin(&cmd.pin).map_err(|_| AppError::unauthorized(PIN_FAILED))?;

        if !verify_password(cmd.pin.trim(), &state.pin_hash)? {
            self.record_failure(cmd.user_id, &state).await?;

            return Err(AppError::unauthorized(PIN_FAILED));
        }

        // PIN benar membuka hitungan lagi agar pengguna sah tidak terkunci.
        if state.failed_attempts > 0 || state.locked_until.is_some() {
            self.pins.record_pin_attempt(cmd.user_id, 0, None).await?;
        }

        Ok(cmd.user_id)
    }

    /// Menambah hitungan salah dan mengunci PIN bila batasnya tercapai.
    ///
    /// Kunci yang sudah lewat waktu memulai hitungan dari awal, sehingga satu
    /// PIN salah setelah kunci habis tidak langsung mengunci lagi.
    async fn record_failure(&self, user_id: Uuid, state: &PinState) -> Result<(), AppError> {
        let sebelumnya = if state.locked_until.is_some() {
            0
        } else {
            state.failed_attempts
        };
        let percobaan = sebelumnya + 1;

        let locked_until = if percobaan >= PIN_MAX_ATTEMPTS {
            Some(
                Timestamp::now()
                    .checked_add(SignedDuration::from_secs(PIN_LOCK_SECONDS))
                    .map_err(|err| AppError::Internal(anyhow::Error::new(err)))?,
            )
        } else {
            None
        };

        self.pins
            .record_pin_attempt(user_id, percobaan, locked_until)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakePinRepository;
    use shared::password::hash_password;

    async fn siapkan() -> (FakePinRepository, Uuid) {
        let pins = FakePinRepository::new();
        let user_id = Uuid::now_v7();
        let hash = hash_password("123456").expect("hash PIN harus sukses");
        pins.seed_pin(user_id, &hash);

        (pins, user_id)
    }

    async fn coba(pins: &FakePinRepository, user_id: Uuid, pin: &str) -> Result<Uuid, AppError> {
        VerifyPinHandler::new(pins)
            .handle(VerifyPinCommand {
                user_id,
                pin: pin.into(),
            })
            .await
    }

    #[tokio::test]
    async fn pin_benar_mengembalikan_id_user() {
        let (pins, user_id) = siapkan().await;

        let hasil = coba(&pins, user_id, " 123456 ")
            .await
            .expect("PIN benar harus lolos");

        assert_eq!(hasil, user_id);
    }

    #[tokio::test]
    async fn pin_salah_atau_tanpa_pin_ditolak_401() {
        let (pins, user_id) = siapkan().await;
        let lain = Uuid::now_v7();

        for (id, pin) in [(user_id, "000000"), (user_id, "12ab"), (lain, "123456")] {
            let err = coba(&pins, id, pin).await.expect_err("PIN harus ditolak");

            assert!(matches!(err, AppError::Unauthorized(_)));
        }
    }

    #[tokio::test]
    async fn pin_salah_berulang_mengunci_selama_batas() {
        let (pins, user_id) = siapkan().await;

        for _ in 0..PIN_MAX_ATTEMPTS {
            let err = coba(&pins, user_id, "000000")
                .await
                .expect_err("PIN salah harus ditolak");

            assert!(matches!(err, AppError::Unauthorized(_)));
        }

        let state = pins
            .find_pin_state(user_id)
            .await
            .expect("query sukses")
            .expect("PIN terdaftar");
        assert_eq!(state.failed_attempts, PIN_MAX_ATTEMPTS);
        assert!(
            state
                .locked_until
                .is_some_and(|until| until > Timestamp::now())
        );

        // PIN benar pun ditolak selama kunci berjalan.
        let err = coba(&pins, user_id, "123456")
            .await
            .expect_err("PIN terkunci harus ditolak");

        assert!(matches!(err, AppError::RateLimited(_)));
    }

    #[tokio::test]
    async fn pin_benar_mengosongkan_hitungan_salah() {
        let (pins, user_id) = siapkan().await;

        for _ in 0..PIN_MAX_ATTEMPTS - 1 {
            coba(&pins, user_id, "000000")
                .await
                .expect_err("PIN salah harus ditolak");
        }

        coba(&pins, user_id, "123456")
            .await
            .expect("PIN benar harus lolos");

        let state = pins
            .find_pin_state(user_id)
            .await
            .expect("query sukses")
            .expect("PIN terdaftar");
        assert_eq!(state.failed_attempts, 0);
        assert!(state.locked_until.is_none());
    }
}
