use crate::{
    domain::pos_register::{PosRegister, PosRegisterStatus},
    ports::pos_register_repository::PosRegisterRepository,
};
use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

pub struct UpdatePosRegisterCommand {
    pub id: Uuid,
    pub name: String,
    pub code: String,
    pub starting_cash: BigDecimal,
    pub status: PosRegisterStatus,
}

pub struct UpdatePosRegisterHandler<'a> {
    repo: &'a dyn PosRegisterRepository,
}

impl<'a> UpdatePosRegisterHandler<'a> {
    pub fn new(repo: &'a dyn PosRegisterRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: UpdatePosRegisterCommand) -> Result<PosRegister, AppError> {
        let mut register = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("register tidak ditemukan"))?;

        register
            .update(cmd.name, cmd.code, cmd.starting_cash, cmd.status)
            .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.update(&register).await?;

        Ok(register)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakePosRegisterRepository;

    #[tokio::test]
    async fn update_register_menyimpan_perubahan() {
        let repo = FakePosRegisterRepository::new();
        let created = PosRegister::new("Kasir 1", "POS-01", BigDecimal::from(0), uuid::Uuid::nil())
            .expect("data valid");
        repo.create(&created).await.expect("seed");

        let handler = UpdatePosRegisterHandler::new(&repo);
        let register = handler
            .handle(UpdatePosRegisterCommand {
                id: created.id,
                name: "  Kasir Utama  ".into(),
                code: "POS-01".into(),
                starting_cash: BigDecimal::from(50_000),
                status: PosRegisterStatus::Active,
            })
            .await
            .expect("update harus sukses");

        assert_eq!(register.name, "Kasir Utama");
        assert_eq!(register.starting_cash, BigDecimal::from(50_000));
    }

    #[tokio::test]
    async fn update_register_menolak_id_tidak_ada() {
        let repo = FakePosRegisterRepository::new();
        let handler = UpdatePosRegisterHandler::new(&repo);

        let err = handler
            .handle(UpdatePosRegisterCommand {
                id: Uuid::now_v7(),
                name: "Kasir".into(),
                code: "POS-01".into(),
                starting_cash: BigDecimal::from(0),
                status: PosRegisterStatus::Active,
            })
            .await
            .expect_err("id tidak ada harus ditolak");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
