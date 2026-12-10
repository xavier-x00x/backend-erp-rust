use crate::{
    domain::pos_invoice::PosInvoice,
    domain::pos_return::{NewReturnItem, PosReturn, PosReturnItem},
    ports::{
        pos_invoice_repository::PosInvoiceRepository, pos_return_repository::PosReturnRepository,
        pos_session_repository::PosSessionRepository,
    },
};
use bigdecimal::{BigDecimal, RoundingMode, Signed, Zero};
use finance::{
    cqrs::commands::post_journal_entry::{
        JournalPostingLine, PostJournalEntryCommand, PostJournalEntryHandler,
    },
    ports::journal_posting_repository::JournalPostingRepository,
};
use inventory::{
    cqrs::commands::add_stock::{AddStockCommand, AddStockHandler},
    ports::stock_repository::StockRepository,
};
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

/// Kode akun kas, bank, dan pendapatan dari `0004_seed_core.sql`.
const CASH_ACCOUNT_CODE: &str = "1-1000";
const BANK_ACCOUNT_CODE: &str = "1-1100";
const SALES_REVENUE_ACCOUNT_CODE: &str = "4-1000";

/// Satu baris retur yang diminta klien.
pub struct PosReturnLineInput {
    pub product_id: Uuid,
    pub quantity: i32,
}

pub struct CreatePosReturnCommand {
    pub pos_invoice_id: Uuid,
    pub reason: Option<String>,
    pub items: Vec<PosReturnLineInput>,
}

pub struct CreatePosReturnHandler<'a> {
    invoice_repo: &'a dyn PosInvoiceRepository,
    return_repo: &'a dyn PosReturnRepository,
    session_repo: &'a dyn PosSessionRepository,
    stock_repo: &'a dyn StockRepository,
    journal_repo: &'a dyn JournalPostingRepository,
}

impl<'a> CreatePosReturnHandler<'a> {
    pub fn new(
        invoice_repo: &'a dyn PosInvoiceRepository,
        return_repo: &'a dyn PosReturnRepository,
        session_repo: &'a dyn PosSessionRepository,
        stock_repo: &'a dyn StockRepository,
        journal_repo: &'a dyn JournalPostingRepository,
    ) -> Self {
        Self {
            invoice_repo,
            return_repo,
            session_repo,
            stock_repo,
            journal_repo,
        }
    }

    /// Membuat retur penuh/sebagian dalam satu transaksi: kunci invoice, cek
    /// sisa yang boleh diretur, kembalikan stok, sesuaikan kas sesi bila tunai,
    /// simpan retur, lalu posting jurnal pembalik.
    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: CreatePosReturnCommand,
    ) -> Result<(PosReturn, Vec<PosReturnItem>), AppError> {
        let (invoice, invoice_items) = self
            .invoice_repo
            .find_by_id_for_update(uow, cmd.pos_invoice_id)
            .await?
            .ok_or_else(|| AppError::not_found("invoice tidak ditemukan"))?;

        let session = self
            .session_repo
            .find_by_id(invoice.pos_session_id)
            .await?
            .ok_or_else(|| AppError::not_found("sesi tidak ditemukan"))?;
        if session.status != crate::domain::pos_session::PosSessionStatus::Open {
            return Err(AppError::conflict("sesi sudah ditutup"));
        }

        if invoice.subtotal.is_zero() {
            return Err(AppError::validation("subtotal invoice tidak valid"));
        }
        let remaining_refund =
            &invoice.total_amount - self.return_repo.returned_total(uow, invoice.id).await?;

        let mut drafts = Vec::with_capacity(cmd.items.len());
        for item in &cmd.items {
            let purchased: i32 = invoice_items
                .iter()
                .filter(|line| line.product_id == item.product_id)
                .map(|line| line.quantity)
                .sum();
            let unit_price = invoice_items
                .iter()
                .find(|line| line.product_id == item.product_id)
                .map(|line| line.unit_price.clone())
                .ok_or_else(|| AppError::validation("produk tidak ada di invoice"))?;

            let returned = self
                .return_repo
                .returned_quantity(uow, invoice.id, item.product_id)
                .await?;
            let requested: i32 = drafts
                .iter()
                .filter(|draft: &&NewReturnItem| draft.product_id == item.product_id)
                .map(|draft| draft.quantity)
                .sum();
            if item.quantity + requested + returned > purchased {
                return Err(AppError::validation(
                    "jumlah retur melebihi jumlah yang dibeli",
                ));
            }

            let gross = &unit_price * BigDecimal::from(item.quantity);
            let refund_amount = allocate_refund(&invoice, &gross)?;
            drafts.push(NewReturnItem {
                product_id: item.product_id,
                quantity: item.quantity,
                refund_amount,
            });
        }

        // Pembulatan per baris tidak boleh membuat total refund melebihi yang
        // sudah dibayar pelanggan; kelebihan dipotong dari baris terakhir.
        let total_refund: BigDecimal = drafts.iter().map(|draft| draft.refund_amount.clone()).sum();
        if total_refund > remaining_refund {
            let excess = &total_refund - &remaining_refund;
            let last = drafts
                .last_mut()
                .ok_or_else(|| AppError::validation("retur minimal punya satu baris"))?;
            if last.refund_amount <= excess {
                return Err(AppError::validation("total retur melebihi total invoice"));
            }
            last.refund_amount = &last.refund_amount - &excess;
        }

        let (pos_return, lines) = PosReturn::build(
            invoice.pos_session_id,
            invoice.customer_id,
            invoice.id,
            cmd.reason.clone(),
            drafts,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        for line in &lines {
            AddStockHandler::new(self.stock_repo)
                .handle(
                    uow,
                    AddStockCommand {
                        product_id: line.product_id,
                        quantity: line.quantity,
                    },
                )
                .await?;
        }

        if invoice.is_cash() {
            self.session_repo
                .subtract_expected_cash(uow, invoice.pos_session_id, &pos_return.total_amount)
                .await?;
        }

        self.return_repo.create(uow, &pos_return, &lines).await?;

        PostJournalEntryHandler::new(self.journal_repo)
            .handle(uow, journal_command(&pos_return, &invoice)?)
            .await?;

        Ok((pos_return, lines))
    }
}

/// Refund satu baris dengan diskon invoice dialokasikan proporsional.
///
/// Refund = bruto baris × (subtotal − diskon) ÷ subtotal, dibulatkan ke rupiah.
fn allocate_refund(invoice: &PosInvoice, gross: &BigDecimal) -> Result<BigDecimal, AppError> {
    if invoice.discount_amount.is_zero() {
        return Ok(gross.with_scale_round(2, RoundingMode::HalfUp));
    }
    let net = &invoice.subtotal - &invoice.discount_amount;
    if net.is_negative() {
        return Err(AppError::validation("diskon invoice tidak valid"));
    }
    let refund = (gross * net) / &invoice.subtotal;

    Ok(refund.with_scale_round(2, RoundingMode::HalfUp))
}

/// Jurnal pembalik retur: debit pendapatan, kredit kas/bank.
fn journal_command(
    pos_return: &PosReturn,
    invoice: &PosInvoice,
) -> Result<PostJournalEntryCommand, AppError> {
    let entry_date = pos_return
        .created_at
        .in_tz("UTC")
        .map_err(|err| AppError::Internal(anyhow::Error::new(err)))?
        .date();
    let description = format!("Retur penjualan POS {}", pos_return.id);
    let zero = BigDecimal::from(0);
    let credit_account = if invoice.is_cash() {
        CASH_ACCOUNT_CODE
    } else {
        BANK_ACCOUNT_CODE
    };

    Ok(PostJournalEntryCommand {
        reference_number: format!("POS-RET-{}", pos_return.id),
        description: Some(description.clone()),
        entry_date,
        notes: None,
        created_by: invoice.server_user_id,
        lines: vec![
            JournalPostingLine {
                account_code: SALES_REVENUE_ACCOUNT_CODE.to_string(),
                debit: pos_return.total_amount.clone(),
                credit: zero.clone(),
                description: Some(description.clone()),
            },
            JournalPostingLine {
                account_code: credit_account.to_string(),
                debit: zero,
                credit: pos_return.total_amount.clone(),
                description: Some(description),
            },
        ],
    })
}
