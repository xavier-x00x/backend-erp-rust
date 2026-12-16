use crate::{
    domain::pos_invoice::{PosInvoice, STATUS_VOID},
    ports::{
        pos_invoice_repository::PosInvoiceRepository, pos_return_repository::PosReturnRepository,
        pos_session_repository::PosSessionRepository,
    },
};
use bigdecimal::BigDecimal;
use inventory::ports::inventory_stock_repository::InventoryStockRepository;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

pub struct VoidPosInvoiceCommand {
    pub invoice_id: Uuid,
    pub voided_by_id: Uuid,
    pub void_reason: String,
}

pub struct VoidPosInvoiceHandler<'a> {
    invoice_repo: &'a dyn PosInvoiceRepository,
    session_repo: &'a dyn PosSessionRepository,
    return_repo: &'a dyn PosReturnRepository,
    inventory_repo: &'a dyn InventoryStockRepository,
}

impl<'a> VoidPosInvoiceHandler<'a> {
    pub fn new(
        invoice_repo: &'a dyn PosInvoiceRepository,
        session_repo: &'a dyn PosSessionRepository,
        return_repo: &'a dyn PosReturnRepository,
        inventory_repo: &'a dyn InventoryStockRepository,
    ) -> Self {
        Self {
            invoice_repo,
            session_repo,
            return_repo,
            inventory_repo,
        }
    }

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: VoidPosInvoiceCommand,
    ) -> Result<PosInvoice, AppError> {
        let (mut invoice, items) = self
            .invoice_repo
            .find_by_id_for_update(uow, cmd.invoice_id)
            .await?
            .ok_or_else(|| AppError::not_found("faktur penjualan tidak ditemukan"))?;

        if invoice.status == STATUS_VOID {
            return Err(AppError::conflict(
                "faktur penjualan sudah dibatalkan (VOID)",
            ));
        }

        // Retur sudah mengembalikan stok dan uang; void tidak boleh mengembalikan lagi.
        if self.return_repo.returned_total(uow, invoice.id).await? > 0 {
            return Err(AppError::conflict(
                "faktur penjualan sudah diretur, tidak bisa dibatalkan (VOID)",
            ));
        }

        self.invoice_repo
            .set_status(uow, cmd.invoice_id, STATUS_VOID)
            .await?;

        let session = self
            .session_repo
            .find_by_id(invoice.pos_session_id)
            .await?
            .ok_or_else(|| AppError::not_found("sesi tidak ditemukan"))?;

        // Kembalikan stok untuk setiap baris.
        for item in &items {
            if item.quantity > 0 {
                self.inventory_repo
                    .update_stock(
                        uow,
                        session.warehouse_id,
                        item.product_id,
                        item.quantity.clone(),
                        BigDecimal::from(0),
                    )
                    .await?;
            }
        }

        // Kurangi kas yang diharapkan bila invoice tunai.
        if invoice.is_cash() {
            self.session_repo
                .subtract_expected_cash(uow, invoice.pos_session_id, &invoice.total_amount)
                .await?;
        }

        invoice.status = STATUS_VOID.to_string();
        Ok(invoice)
    }
}
