//! Command logout: menandai `revoked_at` pada sesi milik token.

use shared::{error::AppError, token::hash_token};

use crate::ports::session_repository::SessionRepository;

/// Niat logout dengan token yang sedang dipakai.
pub struct LogoutCommand {
    pub token: String,
}

/// Penanganan command logout.
pub struct LogoutHandler<'a> {
    sessions: &'a dyn SessionRepository,
}

impl<'a> LogoutHandler<'a> {
    pub fn new(sessions: &'a dyn SessionRepository) -> Self {
        Self { sessions }
    }

    /// Idempoten: token yang sudah dicabut atau tidak dikenal tetap dijawab
    /// sukses, karena hasil yang diinginkan klien ("saya tidak login lagi")
    /// sudah tercapai dan tidak ada informasi berguna yang perlu dibocorkan.
    pub async fn handle(&self, cmd: LogoutCommand) -> Result<(), AppError> {
        self.sessions
            .revoke_by_token_hash(&hash_token(&cmd.token))
            .await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeSessionRepository;

    #[tokio::test]
    async fn logout_mencabut_sesi_yang_sesuai() {
        let sessions = FakeSessionRepository::new();
        let token = "token-uji";
        sessions
            .create(&crate::ports::session_repository::Session {
                id: uuid::Uuid::now_v7(),
                user_id: uuid::Uuid::now_v7(),
                token_hash: hash_token(token),
                expires_at: jiff::Timestamp::now(),
                revoked_at: None,
                created_at: jiff::Timestamp::now(),
            })
            .await
            .expect("seed sesi sukses");

        LogoutHandler::new(&sessions)
            .handle(LogoutCommand {
                token: token.into(),
            })
            .await
            .expect("logout harus sukses");

        let sesi = sessions
            .find_by_token_hash(&hash_token(token))
            .await
            .expect("query sukses")
            .expect("sesi harus ada");
        assert!(sesi.revoked_at.is_some());
    }

    #[tokio::test]
    async fn logout_token_tidak_dikenal_tetap_sukses() {
        let sessions = FakeSessionRepository::new();

        LogoutHandler::new(&sessions)
            .handle(LogoutCommand {
                token: "tidak-ada".into(),
            })
            .await
            .expect("logout idempoten");
    }
}
