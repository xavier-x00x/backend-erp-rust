//! Command untuk mengubah profil user (nama lengkap dan role).

use shared::error::AppError;
use uuid::Uuid;

use crate::ports::user_repository::UserRepository;

/// Niat mengubah profil satu user. `None` berarti field tidak diubah.
pub struct UpdateUserCommand {
    pub id: Uuid,
    pub full_name: Option<String>,
    pub role: Option<String>,
    pub store_id: Option<Uuid>,
    pub is_active: Option<bool>,
}

/// Penanganan command ubah profil.
pub struct UpdateUserHandler<'a> {
    repo: &'a dyn UserRepository,
}

impl<'a> UpdateUserHandler<'a> {
    pub fn new(repo: &'a dyn UserRepository) -> Self {
        Self { repo }
    }

    /// Mengembalikan `()`; presentation mengambil ulang lewat query.
    pub async fn handle(&self, cmd: UpdateUserCommand) -> Result<(), AppError> {
        let mut user = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("user tidak ditemukan"))?;

        user.update_profile(cmd.full_name, cmd.role)
            .map_err(|err| AppError::validation(err.to_string()))?;
        if let Some(store_id) = cmd.store_id {
            user.store_id = Some(store_id);
        }
        if let Some(is_active) = cmd.is_active {
            if is_active {
                user.activate();
            } else {
                user.deactivate();
            }
        }

        self.repo.update_profile(&user).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::user::User, ports::testing::FakeUserRepository};

    #[tokio::test]
    async fn update_user_mengubah_nama_dan_role() {
        let repo = FakeUserRepository::new();
        let user = User::new("budi@contoh.com", "hash", None, None).expect("data valid");
        repo.seed(user.clone());

        UpdateUserHandler::new(&repo)
            .handle(UpdateUserCommand {
                id: user.id,
                full_name: Some("  Budi Santoso ".into()),
                role: Some("Kasir".into()),
                store_id: None,
                is_active: None,
            })
            .await
            .expect("update harus sukses");

        let tersimpan = repo
            .find_by_id(user.id)
            .await
            .expect("query sukses")
            .expect("user harus ada");
        assert_eq!(tersimpan.full_name.as_deref(), Some("Budi Santoso"));
        assert_eq!(tersimpan.role, "kasir");
    }

    #[tokio::test]
    async fn update_user_mengembalikan_not_found() {
        let repo = FakeUserRepository::new();

        let err = UpdateUserHandler::new(&repo)
            .handle(UpdateUserCommand {
                id: Uuid::now_v7(),
                full_name: Some("Siapa".into()),
                role: None,
                store_id: None,
                is_active: None,
            })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
