use crate::domain::purchase_invoice::PurchaseInvoice;
use crate::ports::purchase_invoice_repository::PurchaseInvoiceRepository;
use bigdecimal::BigDecimal;
use jiff::civil::Date;
use shared::error::AppError;
use uuid::Uuid;

pub struct CreatePurchaseInvoiceCommand {
    pub purchase_order_id: Option<Uuid>,
    pub supplier_id: Uuid,
    pub invoice_number: String,
    pub issue_date: Date,
    pub due_date: Option<Date>,
    pub total_amount: BigDecimal,
    pub tax_amount: BigDecimal,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
}

pub struct CreatePurchaseInvoiceHandler<'a> {
    repo: &'a dyn PurchaseInvoiceRepository,
}

impl<'a> CreatePurchaseInvoiceHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseInvoiceRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: CreatePurchaseInvoiceCommand,
    ) -> Result<PurchaseInvoice, AppError> {
        let invoice = PurchaseInvoice::new(
            cmd.purchase_order_id,
            cmd.supplier_id,
            cmd.invoice_number,
            cmd.issue_date,
            cmd.due_date,
            cmd.total_amount,
            cmd.tax_amount,
            cmd.notes,
            cmd.created_by,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.create(&invoice).await?;

        Ok(invoice)
    }
}
