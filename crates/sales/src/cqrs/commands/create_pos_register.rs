use crate::{
    domain::pos_register::PosRegister, ports::pos_register_repository::PosRegisterRepository,
};
use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

pub struct CreatePosRegisterCommand {
    pub name: String,
    pub code: String,
    pub starting_cash: BigDecimal,
    pub warehouse_id: Uuid,
    pub store_id: Option<Uuid>,
}

pub struct CreatePosRegisterHandler<'a> {
    repo: &'a dyn PosRegisterRepository,
}

impl<'a> CreatePosRegisterHandler<'a> {
    pub fn new(repo: &'a dyn PosRegisterRepository) -> Self {
        Self { repo }
    }

    /// Menyimpan register baru. Kode duplikat ditolak sebagai `409` sebelum
    /// `INSERT`; unique index `uq_pos_registers_code` tetap menjadi pengaman
    /// terakhir (repository menerjemahkan error 1062).
    pub async fn handle(&self, cmd: CreatePosRegisterCommand) -> Result<PosRegister, AppError> {
        let mut register =
            PosRegister::new(cmd.name, cmd.code, cmd.starting_cash, cmd.warehouse_id)
                .map_err(|err| AppError::validation(err.to_string()))?;
        register.store_id = cmd.store_id;

        if self.repo.find_by_code(&register.code).await?.is_some() {
            return Err(AppError::conflict("kode register sudah dipakai"));
        }

        self.repo.create(&register).await?;

        Ok(register)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakePosRegisterRepository;

    fn command(code: &str, cash: i64) -> CreatePosRegisterCommand {
        CreatePosRegisterCommand {
            name: "Kasir 1".into(),
            code: code.into(),
            starting_cash: BigDecimal::from(cash),
            warehouse_id: Uuid::nil(),
            store_id: None,
        }
    }

    #[tokio::test]
    async fn create_register_menyimpan_data_baru() {
        let repo = FakePosRegisterRepository::new();
        let handler = CreatePosRegisterHandler::new(&repo);

        let register = handler
            .handle(command("  POS-01  ", 100_000))
            .await
            .expect("pembuatan harus sukses");

        assert_eq!(repo.len(), 1);
        assert_eq!(register.code, "POS-01");
        assert_eq!(register.starting_cash, BigDecimal::from(100_000));
    }

    #[tokio::test]
    async fn create_register_menolak_kode_duplikat() {
        let repo = FakePosRegisterRepository::new();
        let handler = CreatePosRegisterHandler::new(&repo);

        handler
            .handle(command("POS-01", 0))
            .await
            .expect("pembuatan pertama harus sukses");

        let err = handler
            .handle(command(" POS-01 ", 0))
            .await
            .expect_err("kode sama harus ditolak");

        assert!(matches!(err, AppError::Conflict(_)));
        assert_eq!(repo.len(), 1);
    }

    #[tokio::test]
    async fn create_register_menolak_kas_negatif() {
        let repo = FakePosRegisterRepository::new();
        let handler = CreatePosRegisterHandler::new(&repo);

        let err = handler
            .handle(command("POS-01", -1))
            .await
            .expect_err("kas negatif harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
        assert_eq!(repo.len(), 0);
    }
}
