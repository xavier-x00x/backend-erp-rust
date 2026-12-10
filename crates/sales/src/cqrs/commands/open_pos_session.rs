use crate::{
    domain::pos_session::PosSession,
    ports::{
        pos_register_repository::PosRegisterRepository,
        pos_session_repository::PosSessionRepository,
    },
};
use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

pub struct OpenPosSessionCommand {
    pub pos_register_id: Uuid,
    pub user_id: Uuid,
    pub start_cash: BigDecimal,
}

pub struct OpenPosSessionHandler<'a> {
    session_repo: &'a dyn PosSessionRepository,
    register_repo: &'a dyn PosRegisterRepository,
}

impl<'a> OpenPosSessionHandler<'a> {
    pub fn new(
        session_repo: &'a dyn PosSessionRepository,
        register_repo: &'a dyn PosRegisterRepository,
    ) -> Self {
        Self {
            session_repo,
            register_repo,
        }
    }

    /// Membuka sesi baru untuk satu register.
    ///
    /// Register harus ada dan aktif, dan belum boleh punya sesi terbuka.
    pub async fn handle(&self, cmd: OpenPosSessionCommand) -> Result<PosSession, AppError> {
        // Validasi bentuk dulu agar input tidak valid selalu 422, bukan 409.
        let session = PosSession::open(cmd.pos_register_id, cmd.user_id, cmd.start_cash)
            .map_err(|err| AppError::validation(err.to_string()))?;

        let register = self
            .register_repo
            .find_by_id(cmd.pos_register_id)
            .await?
            .ok_or_else(|| AppError::not_found("register tidak ditemukan"))?;
        if register.status != crate::domain::pos_register::PosRegisterStatus::Active {
            return Err(AppError::validation("register tidak aktif"));
        }

        if self
            .session_repo
            .find_open_by_register(cmd.pos_register_id)
            .await?
            .is_some()
        {
            return Err(AppError::conflict("register masih punya sesi terbuka"));
        }

        self.session_repo.create(&session).await?;

        Ok(session)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        domain::pos_register::PosRegister,
        ports::testing::{FakePosRegisterRepository, FakePosSessionRepository},
    };

    async fn seed_register(repo: &FakePosRegisterRepository, active: bool) -> Uuid {
        let mut register = PosRegister::new("Kasir 1", "POS-01", BigDecimal::from(0))
            .expect("data register valid");
        if !active {
            register.deactivate();
        }
        repo.create(&register).await.expect("seed register");
        register.id
    }

    #[tokio::test]
    async fn open_session_menyimpan_sesi_baru() {
        let session_repo = FakePosSessionRepository::new();
        let register_repo = FakePosRegisterRepository::new();
        let register_id = seed_register(&register_repo, true).await;
        let handler = OpenPosSessionHandler::new(&session_repo, &register_repo);

        let session = handler
            .handle(OpenPosSessionCommand {
                pos_register_id: register_id,
                user_id: Uuid::now_v7(),
                start_cash: BigDecimal::from(100_000),
            })
            .await
            .expect("buka sesi harus sukses");

        assert_eq!(session_repo.len(), 1);
        assert_eq!(session.pos_register_id, register_id);
        assert_eq!(session.expected_cash, BigDecimal::from(100_000));
    }

    #[tokio::test]
    async fn open_session_menolak_register_tidak_ada() {
        let session_repo = FakePosSessionRepository::new();
        let register_repo = FakePosRegisterRepository::new();
        let handler = OpenPosSessionHandler::new(&session_repo, &register_repo);

        let err = handler
            .handle(OpenPosSessionCommand {
                pos_register_id: Uuid::now_v7(),
                user_id: Uuid::now_v7(),
                start_cash: BigDecimal::from(0),
            })
            .await
            .expect_err("register tidak ada harus ditolak");

        assert!(matches!(err, AppError::NotFound(_)));
        assert_eq!(session_repo.len(), 0);
    }

    #[tokio::test]
    async fn open_session_menolak_register_nonaktif() {
        let session_repo = FakePosSessionRepository::new();
        let register_repo = FakePosRegisterRepository::new();
        let register_id = seed_register(&register_repo, false).await;
        let handler = OpenPosSessionHandler::new(&session_repo, &register_repo);

        let err = handler
            .handle(OpenPosSessionCommand {
                pos_register_id: register_id,
                user_id: Uuid::now_v7(),
                start_cash: BigDecimal::from(0),
            })
            .await
            .expect_err("register nonaktif harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
    }

    #[tokio::test]
    async fn open_session_menolak_sesi_terbuka_ganda() {
        let session_repo = FakePosSessionRepository::new();
        let register_repo = FakePosRegisterRepository::new();
        let register_id = seed_register(&register_repo, true).await;
        let handler = OpenPosSessionHandler::new(&session_repo, &register_repo);
        let command = || OpenPosSessionCommand {
            pos_register_id: register_id,
            user_id: Uuid::now_v7(),
            start_cash: BigDecimal::from(0),
        };

        handler
            .handle(command())
            .await
            .expect("sesi pertama sukses");
        let err = handler
            .handle(command())
            .await
            .expect_err("sesi kedua harus ditolak");

        assert!(matches!(err, AppError::Conflict(_)));
        assert_eq!(session_repo.len(), 1);
    }
}
