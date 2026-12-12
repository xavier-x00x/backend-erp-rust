//! Command menonaktifkan user (`DELETE` pada API).

use shared::error::AppError;
use uuid::Uuid;

use crate::ports::user_repository::UserRepository;

/// Niat menonaktifkan user tanpa menghapus barisnya.
pub struct DeactivateUserCommand {
    pub id: Uuid,
}

/// Penanganan command nonaktifkan user.
pub struct DeactivateUserHandler<'a> {
    repo: &'a dyn UserRepository,
}

impl<'a> DeactivateUserHandler<'a> {
    pub fn new(repo: &'a dyn UserRepository) -> Self {
        Self { repo }
    }

    /// Baris user dipertahankan karena `user_sessions` dan kolom `*_by`
    /// di modul lain masih merujuknya lewat foreign key. Nonaktifkan ulang
    /// tetap sukses; `NotFound` hanya muncul untuk ID yang tidak pernah ada.
    pub async fn handle(&self, cmd: DeactivateUserCommand) -> Result<(), AppError> {
        self.repo.set_active(cmd.id, false).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::user::User, ports::testing::FakeUserRepository};

    #[tokio::test]
    async fn deactivate_user_menonaktifkan_baris() {
        let repo = FakeUserRepository::new();
        let user = User::new("budi@contoh.com", "hash", None, None).expect("data valid");
        repo.seed(user.clone());

        DeactivateUserHandler::new(&repo)
            .handle(DeactivateUserCommand { id: user.id })
            .await
            .expect("nonaktifkan harus sukses");

        let tersimpan = repo
            .find_by_id(user.id)
            .await
            .expect("query sukses")
            .expect("user harus ada");
        assert!(!tersimpan.is_active);
    }

    #[tokio::test]
    async fn deactivate_user_yang_sudah_nonaktif_tetap_sukses() {
        let repo = FakeUserRepository::new();
        let mut user = User::new("budi@contoh.com", "hash", None, None).expect("data valid");
        user.deactivate();
        repo.seed(user.clone());

        DeactivateUserHandler::new(&repo)
            .handle(DeactivateUserCommand { id: user.id })
            .await
            .expect("nonaktifkan ulang harus sukses");

        assert!(!user.is_active);
    }

    #[tokio::test]
    async fn deactivate_user_mengembalikan_not_found() {
        let repo = FakeUserRepository::new();

        let err = DeactivateUserHandler::new(&repo)
            .handle(DeactivateUserCommand { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
