//! Command reset password oleh admin (tanpa password lama).

use shared::{error::AppError, password::hash_password};
use uuid::Uuid;

use crate::{domain::user::ensure_password, ports::user_repository::UserRepository};

/// Niat mengganti password user lain. Dipakai endpoint admin.
pub struct ResetPasswordCommand {
    pub id: Uuid,
    pub password: String,
}

/// Penanganan command reset password.
pub struct ResetPasswordHandler<'a> {
    repo: &'a dyn UserRepository,
}

impl<'a> ResetPasswordHandler<'a> {
    pub fn new(repo: &'a dyn UserRepository) -> Self {
        Self { repo }
    }

    /// Mengganti hash password. Sesi lama **tidak** dicabut di sini; itu
    /// keputusan terpisah yang belum diminta PRD.
    pub async fn handle(&self, cmd: ResetPasswordCommand) -> Result<(), AppError> {
        ensure_password(&cmd.password).map_err(|err| AppError::validation(err.to_string()))?;

        let mut user = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("user tidak ditemukan"))?;

        let password_hash = hash_password(&cmd.password)?;
        user.replace_password(password_hash);

        self.repo.update_password(&user).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::user::User, ports::testing::FakeUserRepository};
    use shared::password::verify_password;

    #[tokio::test]
    async fn reset_password_mengganti_hash_tersimpan() {
        let repo = FakeUserRepository::new();
        let user = User::new("budi@contoh.com", "hash-lama", None, None).expect("data valid");
        repo.seed(user.clone());

        ResetPasswordHandler::new(&repo)
            .handle(ResetPasswordCommand {
                id: user.id,
                password: "rahasia-baru".into(),
            })
            .await
            .expect("reset harus sukses");

        let tersimpan = repo
            .find_by_id(user.id)
            .await
            .expect("query sukses")
            .expect("user harus ada");
        assert!(
            verify_password("rahasia-baru", &tersimpan.password_hash).expect("verifikasi sukses")
        );
    }

    #[tokio::test]
    async fn reset_password_menolak_password_pendek() {
        let repo = FakeUserRepository::new();
        let user = User::new("budi@contoh.com", "hash-lama", None, None).expect("data valid");
        repo.seed(user.clone());

        let err = ResetPasswordHandler::new(&repo)
            .handle(ResetPasswordCommand {
                id: user.id,
                password: "pendek".into(),
            })
            .await
            .expect_err("password pendek harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
    }
}
