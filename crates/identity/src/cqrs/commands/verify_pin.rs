//! Command memverifikasi PIN user.
//!
//! Modul lain memakai command ini lewat port `PinVerifier` untuk menyetujui
//! tindakan istimewa tanpa membaca tabel `users` sendiri.

use shared::{error::AppError, password::verify_password};
use uuid::Uuid;

use crate::{domain::pin::ensure_pin, ports::pin_repository::PinRepository};

/// Pesan gagal yang sama untuk PIN salah, belum diatur, dan user nonaktif.
pub const PIN_FAILED: &str = "PIN salah atau belum diatur";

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
    /// cara menebak aturan PIN yang tersimpan.
    pub async fn handle(&self, cmd: VerifyPinCommand) -> Result<Uuid, AppError> {
        ensure_pin(&cmd.pin).map_err(|_| AppError::unauthorized(PIN_FAILED))?;

        let pin_hash = self
            .pins
            .find_pin_hash(cmd.user_id)
            .await?
            .ok_or_else(|| AppError::unauthorized(PIN_FAILED))?;

        if !verify_password(cmd.pin.trim(), &pin_hash)? {
            return Err(AppError::unauthorized(PIN_FAILED));
        }

        Ok(cmd.user_id)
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

    #[tokio::test]
    async fn pin_benar_mengembalikan_id_user() {
        let (pins, user_id) = siapkan().await;

        let hasil = VerifyPinHandler::new(&pins)
            .handle(VerifyPinCommand {
                user_id,
                pin: " 123456 ".into(),
            })
            .await
            .expect("PIN benar harus lolos");

        assert_eq!(hasil, user_id);
    }

    #[tokio::test]
    async fn pin_salah_atau_tanpa_pin_ditolak_401() {
        let (pins, user_id) = siapkan().await;
        let lain = Uuid::now_v7();

        for (id, pin) in [(user_id, "000000"), (user_id, "12ab"), (lain, "123456")] {
            let err = VerifyPinHandler::new(&pins)
                .handle(VerifyPinCommand {
                    user_id: id,
                    pin: pin.into(),
                })
                .await
                .expect_err("PIN harus ditolak");

            assert!(matches!(err, AppError::Unauthorized(_)));
        }
    }
}
