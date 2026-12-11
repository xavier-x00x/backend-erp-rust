use crate::{
    domain::promotion::{Promotion, PromotionType},
    ports::PromotionRepository,
};
use bigdecimal::BigDecimal;
use jiff::Timestamp;
use shared::error::AppError;
use uuid::Uuid;

pub struct CreatePromotionCommand {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub promotion_type: String,
    pub value: BigDecimal,
    pub start_date: Timestamp,
    pub end_date: Timestamp,
    pub is_active: bool,
    pub usage_limit: Option<i32>,
    pub product_ids: Vec<Uuid>,
}

pub struct CreatePromotionHandler<'a> {
    repo: &'a dyn PromotionRepository,
}

impl<'a> CreatePromotionHandler<'a> {
    pub fn new(repo: &'a dyn PromotionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: CreatePromotionCommand) -> Result<Promotion, AppError> {
        let promotion_type = PromotionType::parse(&cmd.promotion_type)
            .map_err(|err| AppError::validation(err.to_string()))?;

        let promotion = Promotion::new(
            cmd.code,
            cmd.name,
            cmd.description,
            promotion_type,
            cmd.value,
            cmd.start_date,
            cmd.end_date,
            cmd.is_active,
            cmd.usage_limit,
            cmd.product_ids,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        if self.repo.find_by_code(&promotion.code).await?.is_some() {
            return Err(AppError::conflict("kode promo sudah dipakai"));
        }

        self.repo.create(&promotion).await?;

        Ok(promotion)
    }
}
