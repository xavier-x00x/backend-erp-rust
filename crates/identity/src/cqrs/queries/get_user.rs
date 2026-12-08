//! Query mengambil satu user.

use shared::error::AppError;
use uuid::Uuid;

use crate::{domain::user::User, ports::user_repository::UserRepository};

/// Niat membaca satu user berdasarkan ID.
pub struct GetUserQuery {
    pub id: Uuid,
}

/// Penanganan query detail user.
pub struct GetUserHandler<'a> {
    repo: &'a dyn UserRepository,
}

impl<'a> GetUserHandler<'a> {
    pub fn new(repo: &'a dyn UserRepository) -> Self {
        Self { repo }
    }

    /// `404` bila user tidak ada; response memuat `password_hash` tetapi DTO
    /// yang memutuskan untuk tidak menyertakannya (aturan 20.4).
    pub async fn handle(&self, query: GetUserQuery) -> Result<User, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("user tidak ditemukan"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::user::User, ports::testing::FakeUserRepository};

    #[tokio::test]
    async fn get_user_mengembalikan_user_yang_ada() {
        let repo = FakeUserRepository::new();
        let user = User::new("budi@contoh.com", "hash", None, None).expect("data valid");
        repo.seed(user.clone());

        let hasil = GetUserHandler::new(&repo)
            .handle(GetUserQuery { id: user.id })
            .await
            .expect("user harus ditemukan");

        assert_eq!(hasil.email, "budi@contoh.com");
    }

    #[tokio::test]
    async fn get_user_mengembalikan_not_found() {
        let repo = FakeUserRepository::new();

        let err = GetUserHandler::new(&repo)
            .handle(GetUserQuery { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
