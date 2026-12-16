use crate::{
    domain::promotion::{LimitResetPeriod, Promotion, PromotionType},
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
    pub priority: i32,
    pub is_stackable: bool,
    pub apply_multiple: bool,
    pub max_applications: Option<i32>,
    pub limit_per_customer: Option<i32>,
    pub limit_reset_period: Option<String>,
    pub sponsor_supplier_id: Option<Uuid>,
    pub supplier_funding_pct: Option<String>,
    pub store_id: Option<Uuid>,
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
        let limit_reset_period = cmd
            .limit_reset_period
            .as_deref()
            .map(LimitResetPeriod::parse)
            .transpose()
            .map_err(|err| AppError::validation(err.to_string()))?;
        let supplier_funding_pct = match cmd.supplier_funding_pct.as_deref() {
            Some(value) => value
                .parse::<bigdecimal::BigDecimal>()
                .map_err(|_| AppError::validation("persentase beban supplier tidak valid"))?,
            None => bigdecimal::BigDecimal::from(0),
        };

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
                cmd.limit_per_customer,
                limit_reset_period,
                cmd.sponsor_supplier_id,
                supplier_funding_pct,
                cmd.product_ids,
            )
            .map_err(|err| AppError::validation(err.to_string()))?;
        promotion
            .set_rules(
                cmd.priority,
                cmd.is_stackable,
                cmd.apply_multiple,
                cmd.max_applications,
            )
            .map_err(|err| AppError::validation(err.to_string()))?;
        promotion.store_id = cmd.store_id;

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
