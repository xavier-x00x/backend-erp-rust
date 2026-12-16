use crate::domain::purchase_order::PurchaseOrder;
use crate::ports::purchase_order_repository::PurchaseOrderRepository;
use bigdecimal::BigDecimal;
use jiff::civil::Date;
use shared::error::AppError;
use uuid::Uuid;

pub struct CreatePurchaseOrderCommand {
    pub supplier_id: Uuid,
    pub reference_number: String,
    pub total_amount: BigDecimal,
    pub tax_amount: BigDecimal,
    pub discount_amount: BigDecimal,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
    pub expected_delivery: Option<Date>,
    pub warehouse_id: Option<Uuid>,
}

pub struct CreatePurchaseOrderHandler<'a> {
    repo: &'a dyn PurchaseOrderRepository,
}

impl<'a> CreatePurchaseOrderHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseOrderRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: CreatePurchaseOrderCommand) -> Result<PurchaseOrder, AppError> {
        let order = PurchaseOrder::new(
            cmd.supplier_id,
            cmd.reference_number,
            cmd.total_amount,
            cmd.tax_amount,
            cmd.discount_amount,
            cmd.notes,
            cmd.created_by,
            cmd.expected_delivery,
            cmd.warehouse_id,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.create(&order).await?;

        Ok(order)
    }
}
