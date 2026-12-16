use crate::{domain::promotion_usage_log::PromotionUsageLog, ports::PromotionUsageLogRepository};
use bigdecimal::BigDecimal;
use shared::{error::AppError, uow::UnitOfWork};
use time::Date;
use uuid::Uuid;

pub struct CreatePromotionUsageLogCommand {
    pub promotion_id: Uuid,
    pub customer_id: Option<Uuid>,
    pub product_id: Option<Uuid>,
    pub usage_date: String,
    pub qty_used: BigDecimal,
}

pub struct CreatePromotionUsageLogHandler<'a> {
    repo: &'a dyn PromotionUsageLogRepository,
}

impl<'a> CreatePromotionUsageLogHandler<'a> {
    pub fn new(repo: &'a dyn PromotionUsageLogRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: CreatePromotionUsageLogCommand,
    ) -> Result<PromotionUsageLog, AppError> {
        let usage_date = Date::parse(
            &cmd.usage_date,
            &time::format_description::parse_borrowed::<2>("[year]-[month]-[day]")
                .map_err(|_| AppError::validation("format tanggal tidak valid"))?,
        )
        .map_err(|_| AppError::validation("format tanggal tidak valid"))?;
        let log = PromotionUsageLog::new(
            cmd.promotion_id,
            cmd.customer_id,
            cmd.product_id,
            usage_date,
            cmd.qty_used,
        );
        self.repo.create(uow, &log).await?;
        Ok(log)
    }
}
