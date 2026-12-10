use crate::{
    domain::pos_session::{PosSession, PosSessionStatus},
    ports::pos_session_repository::PosSessionRepository,
};
use bigdecimal::BigDecimal;
use shared::{error::AppError, uow::UnitOfWork};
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
    ///
    /// Baris sesi dikunci `FOR UPDATE` sebelum cek status, sehingga dua request
    /// tutup bersamaan diproses berurutan dan yang kedua mendapat `409`.
    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: ClosePosSessionCommand,
    ) -> Result<PosSession, AppError> {
        let mut session = self
            .repo
            .find_by_id_for_update(uow, cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("sesi tidak ditemukan"))?;

        if session.status != PosSessionStatus::Open {
            return Err(AppError::conflict("sesi sudah ditutup"));
        }

        session
            .close(cmd.actual_cash)
            .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.update(uow, &session).await?;

        Ok(session)
    }
}
