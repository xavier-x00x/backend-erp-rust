//! Command login: verifikasi password → simpan sesi (`token_hash`) → JWT.

use jiff::Timestamp;
use shared::{error::AppError, jwt, password::verify_password, token::hash_token};
use uuid::Uuid;

use crate::{
    domain::user::{User, normalize_email},
    ports::{
        session_repository::{Session, SessionRepository},
        user_repository::UserRepository,
    },
};

/// Pesan gagal yang sengaja sama untuk email tidak terdaftar, password salah,
/// dan user nonaktif (aturan khusus Fase 5 nomor 2).
pub const LOGIN_FAILED: &str = "email atau password salah";

/// Niat login dengan email dan password.
pub struct LoginCommand {
    pub email: String,
    pub password: String,
}

/// Hasil login: token, masa berlakunya, dan user pemilik token.
#[derive(Debug)]
pub struct LoginResult {
    pub token: String,
    pub expires_in: i64,
    pub user: User,
}

/// Penanganan command login.
pub struct LoginHandler<'a> {
    users: &'a dyn UserRepository,
    sessions: &'a dyn SessionRepository,
}

impl<'a> LoginHandler<'a> {
    pub fn new(users: &'a dyn UserRepository, sessions: &'a dyn SessionRepository) -> Self {
        Self { users, sessions }
    }

    /// Menerbitkan token hanya bila user aktif dan password cocok.
    pub async fn handle(
        &self,
        cmd: LoginCommand,
        secret: &str,
        ttl_seconds: i64,
    ) -> Result<LoginResult, AppError> {
        // Email tidak valid diperlakukan sama dengan email tidak terdaftar agar
        // tidak menjadi cara menebak format data yang ada.
        let email =
            normalize_email(&cmd.email).map_err(|_| AppError::unauthorized(LOGIN_FAILED))?;

        let Some(user) = self.users.find_by_email(&email).await? else {
            return Err(AppError::unauthorized(LOGIN_FAILED));
        };

        if !user.can_login() {
            return Err(AppError::unauthorized(LOGIN_FAILED));
        }

        if !verify_password(&cmd.password, &user.password_hash)? {
            return Err(AppError::unauthorized(LOGIN_FAILED));
        }

        let token = jwt::issue_with_store(user.id, &user.role, user.store_id, secret, ttl_seconds)?;
        self.sessions
            .create(&build_session(&token, &user, ttl_seconds)?)
            .await?;

        Ok(LoginResult {
            token,
            expires_in: ttl_seconds,
            user,
        })
    }
}

/// Menyusun baris `user_sessions`. Token asli tidak pernah disimpan.
///
/// Dipakai juga oleh `register` dan `refresh` agar aturan sesi hanya ada di
/// satu tempat.
pub(crate) fn build_session(
    token: &str,
    user: &User,
    ttl_seconds: i64,
) -> Result<Session, AppError> {
    let now = Timestamp::now();
    let expires_at = Timestamp::from_second(now.as_second() + ttl_seconds)
        .map_err(|err| AppError::Internal(anyhow::Error::new(err)))?;

    Ok(Session {
        id: Uuid::now_v7(),
        user_id: user.id,
        token_hash: hash_token(token),
        expires_at,
        revoked_at: None,
        created_at: now,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::{FakeSessionRepository, FakeUserRepository};
    use shared::password::hash_password;

    const SECRET: &str = "rahasia-uji-minimal-32-karakter-ya";

    async fn siapkan() -> (FakeUserRepository, FakeSessionRepository, User) {
        let users = FakeUserRepository::new();
        let sessions = FakeSessionRepository::new();
        let hash = hash_password("rahasia123").expect("hash sukses");
        let user = User::new("budi@contoh.com", hash, None, None).expect("data valid");
        users.seed(user.clone());

        (users, sessions, user)
    }

    #[tokio::test]
    async fn login_berhasil_menerbitkan_token_dan_sesi() {
        let (users, sessions, user) = siapkan().await;

        let hasil = LoginHandler::new(&users, &sessions)
            .handle(
                LoginCommand {
                    email: " BUDI@contoh.com ".into(),
                    password: "rahasia123".into(),
                },
                SECRET,
                3600,
            )
            .await
            .expect("login harus sukses");

        assert_eq!(hasil.user.id, user.id);
        assert_eq!(hasil.expires_in, 3600);

        let claims = jwt::verify(&hasil.token, SECRET).expect("token harus valid");
        assert_eq!(claims.sub, user.id.to_string());

        let sesi = sessions
            .find_by_token_hash(&hash_token(&hasil.token))
            .await
            .expect("query sesi sukses")
            .expect("sesi harus tersimpan");
        assert_ne!(sesi.token_hash, hasil.token);
        assert!(sesi.revoked_at.is_none());
    }

    #[tokio::test]
    async fn login_gagal_untuk_password_salah() {
        let (users, sessions, _) = siapkan().await;

        let err = LoginHandler::new(&users, &sessions)
            .handle(
                LoginCommand {
                    email: "budi@contoh.com".into(),
                    password: "salah".into(),
                },
                SECRET,
                3600,
            )
            .await
            .expect_err("password salah harus ditolak");

        assert!(matches!(err, AppError::Unauthorized(_)));
        assert!(sessions.is_empty());
    }

    #[tokio::test]
    async fn login_gagal_untuk_user_nonaktif() {
        let (users, sessions, user) = siapkan().await;
        users
            .set_active(user.id, false)
            .await
            .expect("nonaktifkan sukses");

        let err = LoginHandler::new(&users, &sessions)
            .handle(
                LoginCommand {
                    email: "budi@contoh.com".into(),
                    password: "rahasia123".into(),
                },
                SECRET,
                3600,
            )
            .await
            .expect_err("user nonaktif tidak boleh login");

        assert!(matches!(err, AppError::Unauthorized(_)));
        assert!(sessions.is_empty());
    }

    #[tokio::test]
    async fn login_gagal_untuk_email_tidak_terdaftar() {
        let (users, sessions, _) = siapkan().await;

        let err = LoginHandler::new(&users, &sessions)
            .handle(
                LoginCommand {
                    email: "tidak-ada@contoh.com".into(),
                    password: "rahasia123".into(),
                },
                SECRET,
                3600,
            )
            .await
            .expect_err("email tidak terdaftar harus ditolak");

        assert!(matches!(err, AppError::Unauthorized(_)));
    }
}
