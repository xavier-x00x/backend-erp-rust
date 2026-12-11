use crate::{
    domain::promotion::{Promotion, PromotionType},
    ports::PromotionRepository,
};
use bigdecimal::BigDecimal;
use jiff::Timestamp;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

pub struct UpdatePromotionCommand {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub promotion_type: String,
    pub value: BigDecimal,
    pub start_date: Timestamp,
    pub end_date: Timestamp,
    pub is_active: bool,
    pub usage_limit: Option<i32>,
    pub times_used: Option<i32>,
    pub product_ids: Vec<Uuid>,
}

pub struct UpdatePromotionHandler<'a> {
    repo: &'a dyn PromotionRepository,
}

impl<'a> UpdatePromotionHandler<'a> {
    pub fn new(repo: &'a dyn PromotionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: UpdatePromotionCommand,
    ) -> Result<Promotion, AppError> {
        let mut promotion = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("promo tidak ditemukan"))?;

        let promotion_type = PromotionType::parse(&cmd.promotion_type)
            .map_err(|err| AppError::validation(err.to_string()))?;

        promotion
            .update(
                cmd.code,
                cmd.name,
                cmd.description,
                promotion_type,
                cmd.value,
                cmd.start_date,
                cmd.end_date,
                cmd.is_active,
                cmd.usage_limit,
                cmd.times_used,
                cmd.product_ids,
            )
            .map_err(|err| AppError::validation(err.to_string()))?;

        // Cek kode duplikat bila berubah.
        if let Some(existing) = self.repo.find_by_code(&promotion.code).await?
            && existing.id != promotion.id
        {
            return Err(AppError::conflict("kode promo sudah dipakai"));
        }

        self.repo.update(uow, &promotion).await?;

        Ok(promotion)
    }
}
