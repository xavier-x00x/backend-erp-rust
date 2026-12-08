//! Command untuk mengganti password milik sendiri.

use shared::{
    error::AppError,
    password::{hash_password, verify_password},
};
use uuid::Uuid;

use crate::{domain::user::ensure_password, ports::user_repository::UserRepository};

/// Niat mengganti password sendiri; password lama wajib benar.
pub struct ChangeOwnPasswordCommand {
    pub user_id: Uuid,
    pub old_password: String,
    pub new_password: String,
}

/// Penanganan command ganti password sendiri.
pub struct ChangeOwnPasswordHandler<'a> {
    repo: &'a dyn UserRepository,
}

impl<'a> ChangeOwnPasswordHandler<'a> {
    pub fn new(repo: &'a dyn UserRepository) -> Self {
        Self { repo }
    }

    /// Password lama salah dijawab `422`, bukan `401`, karena pemanggil sudah
    /// terautentikasi dan yang salah adalah isi form.
    pub async fn handle(&self, cmd: ChangeOwnPasswordCommand) -> Result<(), AppError> {
        let mut user = self
            .repo
            .find_by_id(cmd.user_id)
            .await?
            .ok_or_else(|| AppError::not_found("user tidak ditemukan"))?;

        if !verify_password(&cmd.old_password, &user.password_hash)? {
            return Err(AppError::validation("password lama salah"));
        }

        ensure_password(&cmd.new_password).map_err(|err| AppError::validation(err.to_string()))?;

        let password_hash = hash_password(&cmd.new_password)?;
        user.replace_password(password_hash);

        self.repo.update_password(&user).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::user::User, ports::testing::FakeUserRepository};
    use shared::password::hash_password;

    async fn repo_dengan_user() -> (FakeUserRepository, User) {
        let repo = FakeUserRepository::new();
        let hash = hash_password("rahasia123").expect("hash sukses");
        let user = User::new("budi@contoh.com", hash, None, None).expect("data valid");
        repo.seed(user.clone());

        (repo, user)
    }

    #[tokio::test]
    async fn ganti_password_berhasil_dengan_password_lama_benar() {
        let (repo, user) = repo_dengan_user().await;

        ChangeOwnPasswordHandler::new(&repo)
            .handle(ChangeOwnPasswordCommand {
                user_id: user.id,
                old_password: "rahasia123".into(),
                new_password: "rahasia456".into(),
            })
            .await
            .expect("ganti password harus sukses");

        let tersimpan = repo
            .find_by_id(user.id)
            .await
            .expect("query sukses")
            .expect("user harus ada");
        assert!(
            verify_password("rahasia456", &tersimpan.password_hash).expect("verifikasi sukses")
        );
    }

    #[tokio::test]
    async fn ganti_password_menolak_password_lama_salah() {
        let (repo, user) = repo_dengan_user().await;

        let err = ChangeOwnPasswordHandler::new(&repo)
            .handle(ChangeOwnPasswordCommand {
                user_id: user.id,
                old_password: "salah".into(),
                new_password: "rahasia456".into(),
            })
            .await
            .expect_err("password lama salah harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
    }
}
