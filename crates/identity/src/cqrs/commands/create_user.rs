//! Command untuk membuat user.

use shared::{error::AppError, password::hash_password};
use uuid::Uuid;

use crate::{
    domain::user::{User, ensure_password},
    ports::user_repository::UserRepository,
};

/// Niat membuat satu user baru.
pub struct CreateUserCommand {
    pub email: String,
    pub password: String,
    pub full_name: Option<String>,
    pub role: Option<String>,
    pub store_id: Option<Uuid>,
}

/// Penanganan command; menerima trait agar bisa diuji tanpa database.
pub struct CreateUserHandler<'a> {
    repo: &'a dyn UserRepository,
}

impl<'a> CreateUserHandler<'a> {
    pub fn new(repo: &'a dyn UserRepository) -> Self {
        Self { repo }
    }

    /// Mengembalikan ID user baru.
    ///
    /// Password di-hash di sini karena `bcrypt` milik infrastruktur, bukan
    /// domain. Email duplikat ditolak `409` sebelum `INSERT`.
    pub async fn handle(&self, cmd: CreateUserCommand) -> Result<Uuid, AppError> {
        ensure_password(&cmd.password).map_err(|err| AppError::validation(err.to_string()))?;

        let password_hash = hash_password(&cmd.password)?;
        let mut user = User::new(cmd.email, password_hash, cmd.full_name, cmd.role)
            .map_err(|err| AppError::validation(err.to_string()))?;
        user.store_id = cmd.store_id;

        if self.repo.find_by_email(&user.email).await?.is_some() {
            return Err(AppError::conflict("email sudah terdaftar"));
        }

        self.repo.create(&user).await?;

        Ok(user.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeUserRepository;

    fn command(email: &str) -> CreateUserCommand {
        CreateUserCommand {
            email: email.into(),
            password: "rahasia123".into(),
            full_name: Some("  Budi  ".into()),
            role: None,
            store_id: None,
        }
    }

    #[tokio::test]
    async fn create_user_menyimpan_user_baru() {
        let repo = FakeUserRepository::new();
        let handler = CreateUserHandler::new(&repo);

        let id = handler
            .handle(command("  Budi@Contoh.com "))
            .await
            .expect("pembuatan harus sukses");

        let user = repo
            .find_by_id(id)
            .await
            .expect("query sukses")
            .expect("user harus ada");

        assert_eq!(user.email, "budi@contoh.com");
        assert_eq!(user.full_name.as_deref(), Some("Budi"));
        assert_ne!(user.password_hash, "rahasia123");
    }

    #[tokio::test]
    async fn create_user_menolak_email_duplikat() {
        let repo = FakeUserRepository::new();
        let handler = CreateUserHandler::new(&repo);

        handler
            .handle(command("budi@contoh.com"))
            .await
            .expect("pembuatan pertama sukses");

        let err = handler
            .handle(command("BUDI@contoh.com"))
            .await
            .expect_err("email sama harus ditolak");

        assert!(matches!(err, AppError::Conflict(_)));
        assert_eq!(repo.len(), 1);
    }

    #[tokio::test]
    async fn create_user_menolak_password_pendek() {
        let repo = FakeUserRepository::new();
        let handler = CreateUserHandler::new(&repo);

        let mut cmd = command("budi@contoh.com");
        cmd.password = "123".into();

        let err = handler
            .handle(cmd)
            .await
            .expect_err("password pendek harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
        assert_eq!(repo.len(), 0);
    }
}
