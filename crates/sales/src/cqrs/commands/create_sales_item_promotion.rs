use crate::{
    domain::sales_item_promotion::SalesItemPromotion, ports::SalesItemPromotionRepository,
};
use bigdecimal::BigDecimal;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

pub struct CreateSalesItemPromotionCommand {
    pub pos_invoice_item_id: Uuid,
    pub promotion_id: Uuid,
    pub discount_amount: BigDecimal,
    pub store_burden: BigDecimal,
    pub supplier_burden: BigDecimal,
}

pub struct CreateSalesItemPromotionHandler<'a> {
    repo: &'a dyn SalesItemPromotionRepository,
}

impl<'a> CreateSalesItemPromotionHandler<'a> {
    pub fn new(repo: &'a dyn SalesItemPromotionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: CreateSalesItemPromotionCommand,
    ) -> Result<SalesItemPromotion, AppError> {
        let record = SalesItemPromotion::new(
            cmd.pos_invoice_item_id,
            cmd.promotion_id,
            cmd.discount_amount,
            cmd.store_burden,
            cmd.supplier_burden,
        );
        self.repo.create(uow, &record).await?;
        Ok(record)
    }
}
