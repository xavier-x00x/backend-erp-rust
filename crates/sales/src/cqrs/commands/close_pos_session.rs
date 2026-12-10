use crate::{domain::pos_session::PosSession, ports::pos_session_repository::PosSessionRepository};
use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

pub struct ClosePosSessionCommand {
    pub id: Uuid,
    pub actual_cash: BigDecimal,
}

pub struct ClosePosSessionHandler<'a> {
    repo: &'a dyn PosSessionRepository,
}

impl<'a> ClosePosSessionHandler<'a> {
    pub fn new(repo: &'a dyn PosSessionRepository) -> Self {
        Self { repo }
    }

    /// Menutup sesi dan menyimpan kas aktual beserta selisihnya.
    pub async fn handle(&self, cmd: ClosePosSessionCommand) -> Result<PosSession, AppError> {
        let mut session = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("sesi tidak ditemukan"))?;

        if session.status != crate::domain::pos_session::PosSessionStatus::Open {
            return Err(AppError::conflict("sesi sudah ditutup"));
        }

        session
            .close(cmd.actual_cash)
            .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.update(&session).await?;

        Ok(session)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakePosSessionRepository;

    async fn seed(repo: &FakePosSessionRepository, cash: i64) -> Uuid {
        let session = PosSession::open(Uuid::now_v7(), Uuid::now_v7(), BigDecimal::from(cash))
            .expect("data valid");
        repo.create(&session).await.expect("seed sesi");
        session.id
    }

    #[tokio::test]
    async fn close_session_menyimpan_kas_aktual_dan_selisih() {
        let repo = FakePosSessionRepository::new();
        let id = seed(&repo, 100_000).await;
        let handler = ClosePosSessionHandler::new(&repo);

        let session = handler
            .handle(ClosePosSessionCommand {
                id,
                actual_cash: BigDecimal::from(105_000),
            })
            .await
            .expect("tutup sesi sukses");

        assert_eq!(session.end_cash, Some(BigDecimal::from(105_000)));
        assert_eq!(session.cash_difference, Some(BigDecimal::from(5_000)));
    }

    #[tokio::test]
    async fn close_session_menolak_sesi_sudah_ditutup() {
        let repo = FakePosSessionRepository::new();
        let id = seed(&repo, 0).await;
        let handler = ClosePosSessionHandler::new(&repo);
        handler
            .handle(ClosePosSessionCommand {
                id,
                actual_cash: BigDecimal::from(0),
            })
            .await
            .expect("tutup pertama sukses");

        let err = handler
            .handle(ClosePosSessionCommand {
                id,
                actual_cash: BigDecimal::from(0),
            })
            .await
            .expect_err("tutup kedua harus ditolak");

        assert!(matches!(err, AppError::Conflict(_)));
    }

    #[tokio::test]
    async fn close_session_menolak_id_tidak_ada() {
        let repo = FakePosSessionRepository::new();
        let handler = ClosePosSessionHandler::new(&repo);

        let err = handler
            .handle(ClosePosSessionCommand {
                id: Uuid::now_v7(),
                actual_cash: BigDecimal::from(0),
            })
            .await
            .expect_err("id tidak ada harus ditolak");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
