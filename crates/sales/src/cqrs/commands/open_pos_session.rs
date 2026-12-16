use crate::{
    domain::pos_session::PosSession,
    ports::{
        pos_register_repository::PosRegisterRepository,
        pos_session_repository::PosSessionRepository,
    },
};
use bigdecimal::BigDecimal;
use shared::{error::AppError, uow::UnitOfWork};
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

    /// Membuka sesi baru untuk satu register dalam satu transaksi.
    ///
    /// Baris register dikunci `FOR UPDATE` sebelum cek sesi terbuka, sehingga
    /// dua request bersamaan diproses berurutan dan yang kedua mendapat `409`.
    /// Register harus ada dan aktif.
    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: OpenPosSessionCommand,
    ) -> Result<PosSession, AppError> {
        let register = self
            .register_repo
            .find_by_id_for_update(uow, cmd.pos_register_id)
            .await?
            .ok_or_else(|| AppError::not_found("register tidak ditemukan"))?;
        if register.status != crate::domain::pos_register::PosRegisterStatus::Active {
            return Err(AppError::validation("register tidak aktif"));
        }

        // Validasi bentuk dulu agar input tidak valid selalu 422, bukan 409.
        let mut session = PosSession::open(
            cmd.pos_register_id,
            register.warehouse_id,
            cmd.user_id,
            cmd.start_cash,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;
        session.store_id = register.store_id;

        if self
            .session_repo
            .find_open_by_register(uow, cmd.pos_register_id)
            .await?
            .is_some()
        {
            return Err(AppError::conflict("register masih punya sesi terbuka"));
        }

        self.session_repo.create(uow, &session).await?;

        Ok(session)
    }
}
