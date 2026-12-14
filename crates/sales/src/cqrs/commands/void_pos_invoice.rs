use crate::{
    domain::pos_invoice::{PosInvoice, STATUS_VOID},
    ports::{
        pos_invoice_repository::PosInvoiceRepository, pos_session_repository::PosSessionRepository,
    },
};
use inventory::ports::stock_repository::StockRepository;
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
    stock_repo: &'a dyn StockRepository,
}

impl<'a> VoidPosInvoiceHandler<'a> {
    pub fn new(
        invoice_repo: &'a dyn PosInvoiceRepository,
        session_repo: &'a dyn PosSessionRepository,
        stock_repo: &'a dyn StockRepository,
    ) -> Self {
        Self {
            invoice_repo,
            session_repo,
            stock_repo,
        }
    }

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: VoidPosInvoiceCommand,
    ) -> Result<PosInvoice, AppError> {
        let (invoice, items) = self
            .invoice_repo
            .find_by_id_for_update(uow, cmd.invoice_id)
            .await?
            .ok_or_else(|| AppError::not_found("faktur penjualan tidak ditemukan"))?;

        if invoice.status == STATUS_VOID {
            return Err(AppError::conflict(
                "faktur penjualan sudah dibatalkan (VOID)",
            ));
        }

        self.invoice_repo
            .set_status(uow, cmd.invoice_id, STATUS_VOID)
            .await?;

        // Kembalikan stok untuk setiap baris.
        for item in &items {
            let units = crate::stock_units::to_stock_units(&item.quantity)?;
            if units > 0 {
                self.stock_repo
                    .add_stock(uow, item.product_id, units)
                    .await?;
            }
        }

        // Kurangi kas yang diharapkan bila invoice tunai.
        if invoice.is_cash() {
            self.session_repo
                .subtract_expected_cash(uow, invoice.pos_session_id, &invoice.total_amount)
                .await?;
        }

        let mut updated = invoice;
        updated.status = STATUS_VOID.to_string();
        Ok(updated)
    }
}
