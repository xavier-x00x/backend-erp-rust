use crate::domain::purchase_invoice_item::PurchaseInvoiceItem;
use crate::ports::purchase_invoice_item_repository::PurchaseInvoiceItemRepository;
use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

pub struct CreatePurchaseInvoiceItemCommand {
    pub purchase_invoice_id: Uuid,
    pub product_id: Uuid,
    pub quantity: BigDecimal,
    pub unit_price: BigDecimal,
    pub total_price: BigDecimal,
}

pub struct CreatePurchaseInvoiceItemHandler<'a> {
    repo: &'a dyn PurchaseInvoiceItemRepository,
}

impl<'a> CreatePurchaseInvoiceItemHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseInvoiceItemRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: CreatePurchaseInvoiceItemCommand,
    ) -> Result<PurchaseInvoiceItem, AppError> {
        let item = PurchaseInvoiceItem::new(
            cmd.purchase_invoice_id,
            cmd.product_id,
            cmd.quantity,
            cmd.unit_price,
            cmd.total_price,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.create(&item).await?;

        Ok(item)
    }
}
