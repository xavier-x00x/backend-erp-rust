use crate::{
    domain::pos_invoice::{NewInvoiceItem, PosInvoice, PosInvoiceItem},
    ports::{
        pos_invoice_repository::PosInvoiceRepository, pos_session_repository::PosSessionRepository,
        product_catalog_reader::ProductCatalogReader,
    },
};
use bigdecimal::BigDecimal;
use finance::{
    cqrs::commands::post_journal_entry::{
        JournalPostingLine, PostJournalEntryCommand, PostJournalEntryHandler,
    },
    ports::journal_posting_repository::JournalPostingRepository,
};
use inventory::{
    cqrs::commands::reduce_stock::{ReduceStockCommand, ReduceStockHandler},
    ports::stock_repository::StockRepository,
};
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

/// Kode akun kas, bank, dan pendapatan dari `0004_seed_core.sql`.
const CASH_ACCOUNT_CODE: &str = "1-1000";
const BANK_ACCOUNT_CODE: &str = "1-1100";
const SALES_REVENUE_ACCOUNT_CODE: &str = "4-1000";

/// Satu baris yang diminta klien. Harga diambil dari server.
pub struct PosInvoiceLineInput {
    pub product_id: Uuid,
    pub quantity: i32,
}

pub struct CreatePosInvoiceCommand {
    pub pos_session_id: Uuid,
    pub customer_id: Option<Uuid>,
    pub server_user_id: Option<Uuid>,
    pub payment_method: Option<String>,
    pub discount_amount: BigDecimal,
    pub tax_amount: BigDecimal,
    pub items: Vec<PosInvoiceLineInput>,
}

pub struct CreatePosInvoiceHandler<'a> {
    session_repo: &'a dyn PosSessionRepository,
    invoice_repo: &'a dyn PosInvoiceRepository,
    price_reader: &'a dyn ProductCatalogReader,
    stock_repo: &'a dyn StockRepository,
    journal_repo: &'a dyn JournalPostingRepository,
}

impl<'a> CreatePosInvoiceHandler<'a> {
    pub fn new(
        session_repo: &'a dyn PosSessionRepository,
        invoice_repo: &'a dyn PosInvoiceRepository,
        price_reader: &'a dyn ProductCatalogReader,
        stock_repo: &'a dyn StockRepository,
        journal_repo: &'a dyn JournalPostingRepository,
    ) -> Self {
        Self {
            session_repo,
            invoice_repo,
            price_reader,
            stock_repo,
            journal_repo,
        }
    }

    /// Membuat invoice POS dalam satu transaksi: cek sesi, hitung total,
    /// kurangi stok, simpan invoice, lalu posting jurnal.
    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: CreatePosInvoiceCommand,
    ) -> Result<(PosInvoice, Vec<PosInvoiceItem>), AppError> {
        let session = self
            .session_repo
            .find_by_id(cmd.pos_session_id)
            .await?
            .ok_or_else(|| AppError::not_found("sesi tidak ditemukan"))?;
        if session.status != crate::domain::pos_session::PosSessionStatus::Open {
            return Err(AppError::conflict("sesi sudah ditutup"));
        }

        let mut drafts = Vec::with_capacity(cmd.items.len());
        for item in cmd.items {
            let unit_price = self
                .price_reader
                .find_price(uow, item.product_id)
                .await?
                .ok_or_else(|| AppError::validation("produk tidak ditemukan"))?;
            drafts.push(NewInvoiceItem {
                product_id: item.product_id,
                quantity: item.quantity,
                unit_price,
            });
        }

        let (invoice, items) = PosInvoice::build(
            cmd.pos_session_id,
            cmd.customer_id,
            cmd.server_user_id,
            cmd.payment_method,
            cmd.discount_amount,
            cmd.tax_amount,
            drafts,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        for item in &items {
            ReduceStockHandler::new(self.stock_repo)
                .handle(
                    uow,
                    ReduceStockCommand {
                        product_id: item.product_id,
                        quantity: item.quantity,
                    },
                )
                .await?;
        }

        self.invoice_repo.create(uow, &invoice, &items).await?;

        // Penjualan tunai menambah kas yang diharapkan saat sesi ditutup.
        if is_cash(&invoice) {
            self.session_repo
                .add_expected_cash(uow, invoice.pos_session_id, &invoice.total_amount)
                .await?;
        }

        PostJournalEntryHandler::new(self.journal_repo)
            .handle(uow, journal_command(&invoice)?)
            .await?;

        Ok((invoice, items))
    }
}

/// Benar bila invoice dibayar tunai sehingga kas laci bertambah.
fn is_cash(invoice: &PosInvoice) -> bool {
    invoice
        .payment_method
        .as_deref()
        .is_some_and(|method| method.eq_ignore_ascii_case("CASH"))
}

/// Jurnal penjualan: debit kas/bank, kredit pendapatan.
fn journal_command(invoice: &PosInvoice) -> Result<PostJournalEntryCommand, AppError> {
    let entry_date = invoice
        .created_at
        .in_tz("UTC")
        .map_err(|err| AppError::Internal(anyhow::Error::new(err)))?
        .date();
    let description = format!("Penjualan POS {}", invoice.id);
    let zero = BigDecimal::from(0);
    let debit_account = if is_cash(invoice) {
        CASH_ACCOUNT_CODE
    } else {
        BANK_ACCOUNT_CODE
    };

    Ok(PostJournalEntryCommand {
        reference_number: format!("POS-{}", invoice.id),
        description: Some(description.clone()),
        entry_date,
        notes: None,
        created_by: invoice.server_user_id,
        lines: vec![
            JournalPostingLine {
                account_code: debit_account.to_string(),
                debit: invoice.total_amount.clone(),
                credit: zero.clone(),
                description: Some(description.clone()),
            },
            JournalPostingLine {
                account_code: SALES_REVENUE_ACCOUNT_CODE.to_string(),
                debit: zero,
                credit: invoice.total_amount.clone(),
                description: Some(description),
            },
        ],
    })
}
