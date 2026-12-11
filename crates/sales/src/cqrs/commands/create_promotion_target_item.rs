use crate::{
    domain::promotion_target_item::PromotionTargetItem, ports::PromotionTargetItemRepository,
};
use shared::error::AppError;
use uuid::Uuid;

pub struct CreatePromotionTargetItemCommand {
    pub promotion_id: Uuid,
    pub product_id: Uuid,
    pub is_condition: bool,
}

pub struct CreatePromotionTargetItemHandler<'a> {
    repo: &'a dyn PromotionTargetItemRepository,
}

impl<'a> CreatePromotionTargetItemHandler<'a> {
    pub fn new(repo: &'a dyn PromotionTargetItemRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: CreatePromotionTargetItemCommand,
    ) -> Result<PromotionTargetItem, AppError> {
        let item = PromotionTargetItem::new(cmd.promotion_id, cmd.product_id, cmd.is_condition);
        self.repo.create(&item).await?;
        Ok(item)
    }
}

pub struct DeletePromotionTargetItemCommand {
    pub id: Uuid,
}

pub struct DeletePromotionTargetItemHandler<'a> {
    repo: &'a dyn PromotionTargetItemRepository,
}

impl<'a> DeletePromotionTargetItemHandler<'a> {
    pub fn new(repo: &'a dyn PromotionTargetItemRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: DeletePromotionTargetItemCommand) -> Result<(), AppError> {
        self.repo.delete(cmd.id).await
    }
}
