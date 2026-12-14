use crate::{
    domain::purchase_return::{PurchaseReturn, PurchaseReturnItem},
    ports::{
        purchase_invoice_repository::PurchaseInvoiceRepository,
        purchase_return_repository::PurchaseReturnRepository,
    },
};
use bigdecimal::BigDecimal;
use jiff::civil::Date;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

/// Satu baris retur yang diajukan.
pub struct CreatePurchaseReturnItem {
    pub product_id: Uuid,
    pub quantity: BigDecimal,
    pub unit_price: BigDecimal,
}

pub struct CreatePurchaseReturnCommand {
    pub purchase_invoice_id: Uuid,
    pub warehouse_id: Uuid,
    pub return_date: Date,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
    pub items: Vec<CreatePurchaseReturnItem>,
}

pub struct CreatePurchaseReturnHandler<'a> {
    returns: &'a dyn PurchaseReturnRepository,
    invoices: &'a dyn PurchaseInvoiceRepository,
}

impl<'a> CreatePurchaseReturnHandler<'a> {
    pub fn new(
        returns: &'a dyn PurchaseReturnRepository,
        invoices: &'a dyn PurchaseInvoiceRepository,
    ) -> Self {
        Self { returns, invoices }
    }

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: CreatePurchaseReturnCommand,
    ) -> Result<PurchaseReturn, AppError> {
        if cmd.items.is_empty() {
            return Err(AppError::validation("retur harus punya minimal satu baris"));
        }

        let invoice = self
            .invoices
            .find_by_id(cmd.purchase_invoice_id)
            .await?
            .ok_or_else(|| AppError::not_found("tagihan supplier tidak ditemukan"))?;

        // Baris dibuat dengan id sementara, lalu id induk disamakan.
        let draft_id = Uuid::now_v7();
        let mut subtotal = BigDecimal::from(0);
        let mut items = Vec::with_capacity(cmd.items.len());

        for item in cmd.items {
            let line =
                PurchaseReturnItem::new(draft_id, item.product_id, item.quantity, item.unit_price)
                    .map_err(|err| AppError::validation(err.to_string()))?;
            subtotal += line.total_price.clone();
            items.push(line);
        }

        let purchase_return = PurchaseReturn::new(
            format!("PR/{}", Uuid::now_v7()),
            cmd.return_date,
            invoice.id,
            invoice.supplier_id,
            cmd.warehouse_id,
            subtotal,
            BigDecimal::from(0),
            cmd.notes,
            cmd.created_by,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        for item in &mut items {
            item.purchase_return_id = purchase_return.id;
        }

        self.returns.create(uow, &purchase_return, &items).await?;

        Ok(purchase_return)
    }
}
