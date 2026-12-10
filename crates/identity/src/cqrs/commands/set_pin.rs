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
    use crate::ports::{pin_repository::PinRepository, testing::FakePinRepository};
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
