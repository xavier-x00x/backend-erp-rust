use crate::{
    domain::pos_invoice::{PosInvoice, STATUS_VOID},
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
use inventory::ports::inventory_stock_repository::InventoryStockRepository;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

/// Kode akun kas, bank, dan pendapatan dari `0004_seed_core.sql`.
const CASH_ACCOUNT_CODE: &str = "1-1000";
const BANK_ACCOUNT_CODE: &str = "1-1100";
const SALES_REVENUE_ACCOUNT_CODE: &str = "4-1000";

/// Satu baris retur yang diminta klien.
pub struct PosReturnLineInput {
    pub product_id: Uuid,
    pub quantity: BigDecimal,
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
    inventory_repo: &'a dyn InventoryStockRepository,
    journal_repo: &'a dyn JournalPostingRepository,
}

impl<'a> CreatePosReturnHandler<'a> {
    pub fn new(
        invoice_repo: &'a dyn PosInvoiceRepository,
        return_repo: &'a dyn PosReturnRepository,
        session_repo: &'a dyn PosSessionRepository,
        inventory_repo: &'a dyn InventoryStockRepository,
        journal_repo: &'a dyn JournalPostingRepository,
    ) -> Self {
        Self {
            invoice_repo,
            return_repo,
            session_repo,
            inventory_repo,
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

        if invoice.status == STATUS_VOID {
            return Err(AppError::conflict(
                "invoice sudah dibatalkan (VOID), tidak bisa diretur",
            ));
        }

        let session = self
            .session_repo
            .find_by_id(invoice.pos_session_id)
            .await?
            .ok_or_else(|| AppError::not_found("sesi tidak ditemukan"))?;
        if session.status != crate::domain::pos_session::PosSessionStatus::Open {
            return Err(AppError::conflict("sesi sudah ditutup"));
        }

        let remaining_refund =
            &invoice.total_amount - self.return_repo.returned_total(uow, invoice.id).await?;
        if remaining_refund.is_zero() || remaining_refund.is_negative() {
            return Err(AppError::validation("invoice sudah diretur penuh"));
        }

        // Kumpulkan baris dan total bruto lebih dulu: refund satu request
        // dihitung dari totalnya, lalu dibagi ke baris tanpa sisa pembulatan.
        let mut planned: Vec<(Uuid, BigDecimal, BigDecimal)> = Vec::with_capacity(cmd.items.len());
        let mut gross_total = BigDecimal::from(0);
        for item in &cmd.items {
            let purchased: BigDecimal = invoice_items
                .iter()
                .filter(|line| line.product_id == item.product_id)
                .map(|line| line.quantity.clone())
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
            let requested: BigDecimal = planned
                .iter()
                .filter(|(product_id, _, _)| *product_id == item.product_id)
                .map(|(_, quantity, _)| quantity.clone())
                .sum();
            if &item.quantity + &requested + &returned > purchased {
                return Err(AppError::validation(
                    "jumlah retur melebihi jumlah yang dibeli",
                ));
            }

            let gross = &unit_price * &item.quantity;
            gross_total += gross.clone();
            planned.push((item.product_id, item.quantity.clone(), gross));
        }

        // Refund satu request dibulatkan sekali dan dibatasi sisa yang sudah
        // dibayar. Pembagian ke baris memakai truncation agar baris terakhir
        // menyerap sisa sen tanpa pernah negatif.
        let mut request_refund = proportional_refund(&invoice, &gross_total, RoundingMode::HalfUp);
        if request_refund > remaining_refund {
            request_refund = remaining_refund;
        }

        let mut drafts = Vec::with_capacity(planned.len());
        let mut allocated = BigDecimal::from(0);
        for (index, (product_id, quantity, gross)) in planned.iter().enumerate() {
            let refund_amount = if index + 1 == planned.len() {
                &request_refund - &allocated
            } else {
                proportional_refund(&invoice, gross, RoundingMode::Down)
            };
            allocated += refund_amount.clone();
            drafts.push(NewReturnItem {
                product_id: *product_id,
                quantity: quantity.clone(),
                refund_amount,
            });
        }

        let (mut pos_return, lines) = PosReturn::build(
            invoice.pos_session_id,
            invoice.customer_id,
            invoice.id,
            cmd.reason,
            drafts,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;
        pos_return.store_id = session.store_id;

        for line in &lines {
            if line.quantity > 0 {
                self.inventory_repo
                    .update_stock(
                        uow,
                        session.warehouse_id,
                        line.product_id,
                        line.quantity.clone(),
                        BigDecimal::from(0),
                    )
                    .await?;
            }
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

/// Refund bruto setelah diskon invoice dialokasikan proporsional.
///
/// Refund = bruto × (subtotal − diskon) ÷ subtotal. Pembagian aman karena
/// diskon hanya bisa > 0 bila subtotal > 0 (diskon tidak boleh melebihi
/// subtotal saat invoice dibuat).
fn proportional_refund(
    invoice: &PosInvoice,
    gross: &BigDecimal,
    rounding: RoundingMode,
) -> BigDecimal {
    if invoice.discount_amount.is_zero() {
        return gross.with_scale_round(2, rounding);
    }
    let net = &invoice.subtotal - &invoice.discount_amount;

    ((gross * net) / &invoice.subtotal).with_scale_round(2, rounding)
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
