//! Command menetapkan PIN persetujuan milik user lain (endpoint admin).

use shared::{error::AppError, password::hash_password};
use uuid::Uuid;

use crate::{domain::pin::ensure_pin, ports::pin_repository::PinRepository};

/// Niat menetapkan PIN baru.
pub struct SetPinCommand {
    pub user_id: Uuid,
    pub pin: String,
}

/// Penanganan command penetapan PIN.
pub struct SetPinHandler<'a> {
    pins: &'a dyn PinRepository,
}

impl<'a> SetPinHandler<'a> {
    pub fn new(pins: &'a dyn PinRepository) -> Self {
        Self { pins }
    }

    /// PIN diperiksa bentuknya lebih dulu, lalu disimpan sebagai hash bcrypt.
    pub async fn handle(&self, cmd: SetPinCommand) -> Result<(), AppError> {
        ensure_pin(&cmd.pin).map_err(|err| AppError::validation(err.to_string()))?;

        let pin_hash = hash_password(cmd.pin.trim())?;
        self.pins.set_pin_hash(cmd.user_id, &pin_hash).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        cqrs::commands::verify_pin::{VerifyPinCommand, VerifyPinHandler},
        domain::pin::PIN_MAX_ATTEMPTS,
        ports::{pin_repository::PinRepository, testing::FakePinRepository},
    };
    use shared::password::verify_password;

    #[tokio::test]
    async fn pin_tersimpan_sebagai_hash() {
        let pins = FakePinRepository::new();
        let user_id = Uuid::now_v7();

        SetPinHandler::new(&pins)
            .handle(SetPinCommand {
                user_id,
                pin: "123456".into(),
            })
            .await
            .expect("penetapan PIN harus sukses");

        let state = pins
            .find_pin_state(user_id)
            .await
            .expect("query sukses")
            .expect("PIN harus tersimpan");
        assert_ne!(state.pin_hash, "123456");
        assert!(verify_password("123456", &state.pin_hash).expect("verifikasi sukses"));
    }

    #[tokio::test]
    async fn pin_baru_mengosongkan_hitungan_salah_dan_membuka_kunci() {
        let pins = FakePinRepository::new();
        let user_id = Uuid::now_v7();
        let hash = hash_password("123456").expect("hash PIN harus sukses");
        pins.seed_pin(user_id, &hash);

        // Kunci PIN dengan percobaan salah sampai batas.
        for _ in 0..PIN_MAX_ATTEMPTS {
            VerifyPinHandler::new(&pins)
                .handle(VerifyPinCommand {
                    user_id,
                    pin: "000000".into(),
                })
                .await
                .expect_err("PIN salah harus ditolak");
        }

        let terkunci = pins
            .find_pin_state(user_id)
            .await
            .expect("query sukses")
            .expect("PIN terdaftar");
        assert_eq!(terkunci.failed_attempts, PIN_MAX_ATTEMPTS);
        assert!(terkunci.locked_until.is_some());

        SetPinHandler::new(&pins)
            .handle(SetPinCommand {
                user_id,
                pin: "654321".into(),
            })
            .await
            .expect("penetapan PIN baru harus sukses");

        let sesudah = pins
            .find_pin_state(user_id)
            .await
            .expect("query sukses")
            .expect("PIN terdaftar");
        assert_eq!(sesudah.failed_attempts, 0);
        assert!(sesudah.locked_until.is_none());

        // PIN baru langsung berlaku dan PIN lama ditolak.
        VerifyPinHandler::new(&pins)
            .handle(VerifyPinCommand {
                user_id,
                pin: "654321".into(),
            })
            .await
            .expect("PIN baru harus lolos");

        let err = VerifyPinHandler::new(&pins)
            .handle(VerifyPinCommand {
                user_id,
                pin: "123456".into(),
            })
            .await
            .expect_err("PIN lama harus ditolak");
        assert!(matches!(err, AppError::Unauthorized(_)));
    }

    #[tokio::test]
    async fn pin_bukan_enam_angka_ditolak() {
        let pins = FakePinRepository::new();

        let err = SetPinHandler::new(&pins)
            .handle(SetPinCommand {
                user_id: Uuid::now_v7(),
                pin: "12ab".into(),
            })
            .await
            .expect_err("PIN salah bentuk harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
    }
}
