use crate::{
    domain::{
        pos_invoice::{MAX_VOID_REASON_LEN, PosInvoice, STATUS_VOID},
        pos_session::PosSessionStatus,
    },
    ports::{
        pos_invoice_repository::PosInvoiceRepository, pos_return_repository::PosReturnRepository,
        pos_session_repository::PosSessionRepository,
    },
};
use bigdecimal::BigDecimal;
use finance::{
    cqrs::commands::post_journal_entry::{
        JournalPostingLine, PostJournalEntryCommand, PostJournalEntryHandler,
    },
    ports::journal_posting_repository::JournalPostingRepository,
};
use inventory::ports::inventory_stock_repository::InventoryStockRepository;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

/// Kode akun kas, bank, dan pendapatan dari `0004_seed_core.sql`.
const CASH_ACCOUNT_CODE: &str = "1-1000";
const BANK_ACCOUNT_CODE: &str = "1-1100";
const SALES_REVENUE_ACCOUNT_CODE: &str = "4-1000";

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
    journal_repo: &'a dyn JournalPostingRepository,
}

impl<'a> VoidPosInvoiceHandler<'a> {
    pub fn new(
        invoice_repo: &'a dyn PosInvoiceRepository,
        session_repo: &'a dyn PosSessionRepository,
        return_repo: &'a dyn PosReturnRepository,
        inventory_repo: &'a dyn InventoryStockRepository,
        journal_repo: &'a dyn JournalPostingRepository,
    ) -> Self {
        Self {
            invoice_repo,
            session_repo,
            return_repo,
            inventory_repo,
            journal_repo,
        }
    }

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: VoidPosInvoiceCommand,
    ) -> Result<PosInvoice, AppError> {
        let void_reason = cmd.void_reason.trim();
        if void_reason.chars().count() > MAX_VOID_REASON_LEN {
            return Err(AppError::validation(format!(
                "alasan void maksimal {MAX_VOID_REASON_LEN} karakter"
            )));
        }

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
        if self.return_repo.has_return(uow, invoice.id).await? {
            return Err(AppError::conflict(
                "faktur penjualan sudah diretur, tidak bisa dibatalkan (VOID)",
            ));
        }

        let session = self
            .session_repo
            .find_by_id(invoice.pos_session_id)
            .await?
            .ok_or_else(|| AppError::not_found("sesi tidak ditemukan"))?;
        if session.status != PosSessionStatus::Open {
            return Err(AppError::conflict("sesi sudah ditutup"));
        }

        let now = jiff::Timestamp::now();
        self.invoice_repo
            .mark_void(uow, cmd.invoice_id, cmd.voided_by_id, void_reason, now)
            .await?;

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

        PostJournalEntryHandler::new(self.journal_repo)
            .handle(uow, journal_command(&invoice, cmd.voided_by_id, now)?)
            .await?;

        invoice.status = STATUS_VOID.to_string();
        invoice.voided_by_id = Some(cmd.voided_by_id);
        invoice.void_reason = Some(void_reason.to_string());
        invoice.voided_at = Some(now);
        Ok(invoice)
    }
}

/// Jurnal pembalik void: debit pendapatan, kredit kas/bank.
fn journal_command(
    invoice: &PosInvoice,
    voided_by_id: Uuid,
    voided_at: jiff::Timestamp,
) -> Result<PostJournalEntryCommand, AppError> {
    let entry_date = voided_at
        .in_tz("UTC")
        .map_err(|err| AppError::Internal(anyhow::Error::new(err)))?
        .date();
    let description = format!("Pembatalan penjualan POS {}", invoice.id);
    let zero = BigDecimal::from(0);
    let credit_account = if invoice.is_cash() {
        CASH_ACCOUNT_CODE
    } else {
        BANK_ACCOUNT_CODE
    };

    Ok(PostJournalEntryCommand {
        reference_number: format!("VOID-POS-{}", invoice.id),
        description: Some(description.clone()),
        entry_date,
        notes: None,
        created_by: Some(voided_by_id),
        lines: vec![
            JournalPostingLine {
                account_code: SALES_REVENUE_ACCOUNT_CODE.to_string(),
                debit: invoice.total_amount.clone(),
                credit: zero.clone(),
                description: Some(description.clone()),
            },
            JournalPostingLine {
                account_code: credit_account.to_string(),
                debit: zero,
                credit: invoice.total_amount.clone(),
                description: Some(description),
            },
        ],
    })
}
