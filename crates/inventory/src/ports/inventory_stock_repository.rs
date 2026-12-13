use crate::domain::inventory_stock::InventoryStock;
use bigdecimal::BigDecimal;
use shared::error::AppError;
use shared::uow::UnitOfWork;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait InventoryStockRepository: Send + Sync {
    async fn find_by_warehouse_and_product(
        &self,
        warehouse_id: Uuid,
        product_id: Uuid,
    ) -> Result<Option<InventoryStock>, AppError>;

    async fn deduct_stock(
        &self,
        uow: &mut UnitOfWork<'_>,
        warehouse_id: Uuid,
        product_id: Uuid,
        qty: BigDecimal,
    ) -> Result<(), AppError>;

    async fn update_stock(
        &self,
        uow: &mut UnitOfWork<'_>,
        warehouse_id: Uuid,
        product_id: Uuid,
        qty: BigDecimal,
        net_unit_price: BigDecimal,
    ) -> Result<(), AppError>;

    async fn save(&self, uow: &mut UnitOfWork<'_>, stock: &InventoryStock) -> Result<(), AppError>;
}
