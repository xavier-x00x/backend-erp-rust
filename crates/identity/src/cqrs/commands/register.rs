//! Command pendaftaran mandiri: buat user aktif → simpan sesi → JWT.
//!
//! Berbeda dari `create_user` (dipanggil admin lewat route berpermission),
//! pendaftaran ini publik dan selalu memberi role `DEFAULT_ROLE`. Role yang
//! lebih tinggi hanya bisa diberikan admin.

use shared::{error::AppError, jwt, password::hash_password};
use uuid::Uuid;

use crate::{
    cqrs::commands::login::build_session,
    domain::user::{User, ensure_password},
    ports::{session_repository::SessionRepository, user_repository::UserRepository},
};

/// Niat mendaftar akun baru.
pub struct RegisterCommand {
    pub email: String,
    pub password: String,
    pub full_name: Option<String>,
    pub store_id: Option<Uuid>,
}

/// Hasil pendaftaran: token langsung dipakai seperti hasil login.
#[derive(Debug)]
pub struct RegisterResult {
    pub token: String,
    pub expires_in: i64,
    pub user: User,
}

/// Penanganan command pendaftaran.
pub struct RegisterHandler<'a> {
    users: &'a dyn UserRepository,
    sessions: &'a dyn SessionRepository,
}

impl<'a> RegisterHandler<'a> {
    pub fn new(users: &'a dyn UserRepository, sessions: &'a dyn SessionRepository) -> Self {
        Self { users, sessions }
    }

    /// Membuat user, menyimpan hash sesi, lalu menerbitkan token.
    ///
    /// Email duplikat ditolak `409` sebelum `INSERT`; unique index tetap jadi
    /// jaring pengaman bila dua permintaan berjalan bersamaan.
    pub async fn handle(
        &self,
        cmd: RegisterCommand,
        secret: &str,
        ttl_seconds: i64,
    ) -> Result<RegisterResult, AppError> {
        ensure_password(&cmd.password).map_err(|err| AppError::validation(err.to_string()))?;

        let password_hash = hash_password(&cmd.password)?;
        let mut user = User::new(cmd.email, password_hash, cmd.full_name, None)
            .map_err(|err| AppError::validation(err.to_string()))?;
        user.store_id = cmd.store_id;

        if self.users.find_by_email(&user.email).await?.is_some() {
            return Err(AppError::conflict("email sudah terdaftar"));
        }

        self.users.create(&user).await?;

        let token = jwt::issue_with_store(user.id, &user.role, user.store_id, secret, ttl_seconds)?;
        self.sessions
            .create(&build_session(&token, &user, ttl_seconds)?)
            .await?;

        Ok(RegisterResult {
            token,
            expires_in: ttl_seconds,
            user,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::{FakeSessionRepository, FakeUserRepository};
    use shared::token::hash_token;

    const SECRET: &str = "rahasia-uji-minimal-32-karakter-ya";

    fn command(email: &str) -> RegisterCommand {
        RegisterCommand {
            email: email.into(),
            password: "rahasia123".into(),
            full_name: Some("  Budi  ".into()),
            store_id: None,
        }
    }

    #[tokio::test]
    async fn register_membuat_user_aktif_dan_sesi() {
        let users = FakeUserRepository::new();
        let sessions = FakeSessionRepository::new();

        let hasil = RegisterHandler::new(&users, &sessions)
            .handle(command("  Budi@Contoh.com "), SECRET, 3600)
            .await
            .expect("pendaftaran harus sukses");

        assert_eq!(hasil.user.email, "budi@contoh.com");
        assert_eq!(hasil.user.full_name.as_deref(), Some("Budi"));
        assert_eq!(hasil.user.role, crate::domain::user::DEFAULT_ROLE);
        assert!(hasil.user.is_active);
        assert_ne!(hasil.user.password_hash, "rahasia123");

        let sesi = sessions
            .find_by_token_hash(&hash_token(&hasil.token))
            .await
            .expect("query sesi sukses")
            .expect("sesi harus tersimpan");
        assert!(sesi.revoked_at.is_none());
        assert_eq!(sesi.user_id, hasil.user.id);
    }

    #[tokio::test]
    async fn register_menolak_email_duplikat() {
        let users = FakeUserRepository::new();
        let sessions = FakeSessionRepository::new();
        let handler = RegisterHandler::new(&users, &sessions);

        handler
            .handle(command("budi@contoh.com"), SECRET, 3600)
            .await
            .expect("pendaftaran pertama sukses");

        let err = handler
            .handle(command("BUDI@contoh.com"), SECRET, 3600)
            .await
            .expect_err("email sama harus ditolak");

        assert!(matches!(err, AppError::Conflict(_)));
        assert_eq!(users.len(), 1);
        assert_eq!(sessions.len(), 1);
    }

    #[tokio::test]
    async fn register_menolak_password_pendek() {
        let users = FakeUserRepository::new();
        let sessions = FakeSessionRepository::new();
        let mut cmd = command("budi@contoh.com");
        cmd.password = "123".into();

        let err = RegisterHandler::new(&users, &sessions)
            .handle(cmd, SECRET, 3600)
            .await
            .expect_err("password pendek harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
        assert!(users.is_empty());
        assert!(sessions.is_empty());
    }

    #[tokio::test]
    async fn register_menolak_email_tidak_valid() {
        let users = FakeUserRepository::new();
        let sessions = FakeSessionRepository::new();

        let err = RegisterHandler::new(&users, &sessions)
            .handle(command("bukan-email"), SECRET, 3600)
            .await
            .expect_err("email tidak valid harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
        assert!(users.is_empty());
    }
}
