//! Command refresh: tukar token lama dengan token baru (rotasi sesi).
//!
//! Sumber kebenaran adalah baris `user_sessions`, bukan `exp` pada token.
//! Token yang sudah kedaluwarsa masih diterima selama sesinya belum dicabut
//! dan belum lewat `expires_at`. Setelah rotasi, hash token lama langsung
//! dicabut sehingga token itu tidak bisa dipakai lagi.

use jiff::Timestamp;
use shared::{error::AppError, jwt, token::hash_token};
use uuid::Uuid;

use crate::{
    cqrs::commands::login::build_session,
    ports::{session_repository::SessionRepository, user_repository::UserRepository},
};

/// Pesan gagal yang sama untuk token rusak, sesi dicabut, sesi kedaluwarsa,
/// dan user yang sudah dinonaktifkan.
pub const SESSION_INVALID: &str = "sesi tidak valid atau sudah berakhir";

/// Niat menukar token dengan token baru.
pub struct RefreshCommand {
    pub token: String,
}

/// Token baru beserta masa berlakunya.
#[derive(Debug)]
pub struct RefreshResult {
    pub token: String,
    pub expires_in: i64,
}

/// Penanganan command refresh.
pub struct RefreshHandler<'a> {
    users: &'a dyn UserRepository,
    sessions: &'a dyn SessionRepository,
}

impl<'a> RefreshHandler<'a> {
    pub fn new(users: &'a dyn UserRepository, sessions: &'a dyn SessionRepository) -> Self {
        Self { users, sessions }
    }

    /// Memeriksa sesi, menerbitkan token baru, lalu mencabut token lama.
    ///
    /// Token baru disimpan lebih dulu; bila `INSERT` gagal, sesi lama tetap
    /// bisa dipakai sehingga pengguna tidak ter-logout tanpa sebab.
    pub async fn handle(
        &self,
        cmd: RefreshCommand,
        secret: &str,
        ttl_seconds: i64,
    ) -> Result<RefreshResult, AppError> {
        let claims = jwt::verify_allow_expired(&cmd.token, secret)?;

        let user_id =
            Uuid::parse_str(&claims.sub).map_err(|_| AppError::unauthorized(SESSION_INVALID))?;

        let token_hash = hash_token(&cmd.token);
        let Some(session) = self.sessions.find_by_token_hash(&token_hash).await? else {
            return Err(AppError::unauthorized(SESSION_INVALID));
        };

        if session.revoked_at.is_some() || session.expires_at <= Timestamp::now() {
            return Err(AppError::unauthorized(SESSION_INVALID));
        }

        let Some(user) = self.users.find_by_id(user_id).await? else {
            return Err(AppError::unauthorized(SESSION_INVALID));
        };

        if !user.can_login() {
            return Err(AppError::unauthorized(SESSION_INVALID));
        }

        let token = jwt::issue_with_store(user.id, &user.role, user.store_id, secret, ttl_seconds)?;
        self.sessions
            .create(&build_session(&token, &user, ttl_seconds)?)
            .await?;
        self.sessions.revoke_by_token_hash(&token_hash).await?;

        Ok(RefreshResult {
            token,
            expires_in: ttl_seconds,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        domain::user::User,
        ports::testing::{FakeSessionRepository, FakeUserRepository},
    };
    use shared::password::hash_password;

    const SECRET: &str = "rahasia-uji-minimal-32-karakter-ya";

    fn user_aktif() -> User {
        let hash = hash_password("rahasia123").expect("hash sukses");
        User::new("budi@contoh.com", hash, None, None).expect("data valid")
    }

    /// Menyimpan satu sesi yang cocok dengan `token`.
    async fn simpan_sesi(
        sessions: &FakeSessionRepository,
        user: &User,
        token: &str,
        ttl_sesi: i64,
    ) {
        sessions
            .create(&build_session(token, user, ttl_sesi).expect("sesi valid"))
            .await
            .expect("seed sesi sukses");
    }

    #[tokio::test]
    async fn refresh_memutar_token_dan_mencabut_sesi_lama() {
        let users = FakeUserRepository::new();
        let sessions = FakeSessionRepository::new();
        let user = user_aktif();
        users.seed(user.clone());

        let token = jwt::issue(user.id, &user.role, SECRET, 3600).expect("token valid");
        simpan_sesi(&sessions, &user, &token, 3600).await;

        let hasil = RefreshHandler::new(&users, &sessions)
            .handle(
                RefreshCommand {
                    token: token.clone(),
                },
                SECRET,
                3600,
            )
            .await
            .expect("refresh harus sukses");

        assert_ne!(hasil.token, token);
        assert_eq!(hasil.expires_in, 3600);

        let claims = jwt::verify(&hasil.token, SECRET).expect("token baru harus valid");
        assert_eq!(claims.sub, user.id.to_string());

        let lama = sessions
            .find_by_token_hash(&hash_token(&token))
            .await
            .expect("query sukses")
            .expect("sesi lama harus tetap ada");
        assert!(lama.revoked_at.is_some(), "sesi lama harus dicabut");

        let baru = sessions
            .find_by_token_hash(&hash_token(&hasil.token))
            .await
            .expect("query sukses")
            .expect("sesi baru harus tersimpan");
        assert!(baru.revoked_at.is_none());
    }

    #[tokio::test]
    async fn refresh_menerima_token_kedaluwarsa_bila_sesi_masih_aktif() {
        let users = FakeUserRepository::new();
        let sessions = FakeSessionRepository::new();
        let user = user_aktif();
        users.seed(user.clone());

        // Token sudah lewat `exp`, tetapi sesinya masih jauh dari berakhir.
        let token = jwt::issue(user.id, &user.role, SECRET, -60).expect("token valid");
        simpan_sesi(&sessions, &user, &token, 3600).await;

        let hasil = RefreshHandler::new(&users, &sessions)
            .handle(
                RefreshCommand {
                    token: token.clone(),
                },
                SECRET,
                3600,
            )
            .await
            .expect("token kedaluwarsa harus bisa ditukar selama sesi hidup");

        jwt::verify(&hasil.token, SECRET).expect("token baru harus valid");
        assert!(
            sessions
                .find_by_token_hash(&hash_token(&token))
                .await
                .expect("query sukses")
                .expect("sesi lama ada")
                .revoked_at
                .is_some()
        );
    }

    #[tokio::test]
    async fn refresh_menolak_sesi_dicabut() {
        let users = FakeUserRepository::new();
        let sessions = FakeSessionRepository::new();
        let user = user_aktif();
        users.seed(user.clone());

        let token = jwt::issue(user.id, &user.role, SECRET, 3600).expect("token valid");
        simpan_sesi(&sessions, &user, &token, 3600).await;
        sessions
            .revoke_by_token_hash(&hash_token(&token))
            .await
            .expect("revoke sukses");

        let err = RefreshHandler::new(&users, &sessions)
            .handle(RefreshCommand { token }, SECRET, 3600)
            .await
            .expect_err("sesi dicabut harus ditolak");

        assert!(matches!(err, AppError::Unauthorized(_)));
    }

    #[tokio::test]
    async fn refresh_menolak_sesi_kedaluwarsa() {
        let users = FakeUserRepository::new();
        let sessions = FakeSessionRepository::new();
        let user = user_aktif();
        users.seed(user.clone());

        let token = jwt::issue(user.id, &user.role, SECRET, 3600).expect("token valid");
        simpan_sesi(&sessions, &user, &token, -60).await;

        let err = RefreshHandler::new(&users, &sessions)
            .handle(RefreshCommand { token }, SECRET, 3600)
            .await
            .expect_err("sesi kedaluwarsa harus ditolak");

        assert!(matches!(err, AppError::Unauthorized(_)));
    }

    #[tokio::test]
    async fn refresh_menolak_token_tidak_dikenal() {
        let users = FakeUserRepository::new();
        let sessions = FakeSessionRepository::new();
        let user = user_aktif();
        users.seed(user.clone());

        let token = jwt::issue(user.id, &user.role, SECRET, 3600).expect("token valid");

        let err = RefreshHandler::new(&users, &sessions)
            .handle(RefreshCommand { token }, SECRET, 3600)
            .await
            .expect_err("token tanpa sesi harus ditolak");

        assert!(matches!(err, AppError::Unauthorized(_)));
    }

    #[tokio::test]
    async fn refresh_menolak_user_nonaktif() {
        let users = FakeUserRepository::new();
        let sessions = FakeSessionRepository::new();
        let user = user_aktif();
        users.seed(user.clone());

        let token = jwt::issue(user.id, &user.role, SECRET, 3600).expect("token valid");
        simpan_sesi(&sessions, &user, &token, 3600).await;
        users
            .set_active(user.id, false)
            .await
            .expect("nonaktifkan sukses");

        let err = RefreshHandler::new(&users, &sessions)
            .handle(RefreshCommand { token }, SECRET, 3600)
            .await
            .expect_err("user nonaktif harus ditolak");

        assert!(matches!(err, AppError::Unauthorized(_)));
    }
}
