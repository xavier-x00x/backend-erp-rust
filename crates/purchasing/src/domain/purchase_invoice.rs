use bigdecimal::BigDecimal;
use jiff::{Timestamp, civil::Date};
use uuid::Uuid;

pub const MAX_NUMBER_LEN: usize = 100;
pub const STATUS_PENDING: &str = "pending";

/// Tagihan dari supplier untuk satu pesanan pembelian.
///
/// Kolom `paid_amount`, `payment_method`, dan `paid_at` belum dipakai karena
/// alur pembayaran belum masuk slice ini. Database mengisi `paid_amount` nol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchaseInvoice {
    pub id: Uuid,
    pub purchase_order_id: Option<Uuid>,
    pub supplier_id: Uuid,
    pub invoice_number: String,
    pub issue_date: Date,
    pub due_date: Option<Date>,
    pub status: String,
    pub total_amount: BigDecimal,
    pub tax_amount: BigDecimal,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl PurchaseInvoice {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        purchase_order_id: Option<Uuid>,
        supplier_id: Uuid,
        invoice_number: impl Into<String>,
        issue_date: Date,
        due_date: Option<Date>,
        total_amount: BigDecimal,
        tax_amount: BigDecimal,
        notes: Option<String>,
        created_by: Option<Uuid>,
    ) -> Result<Self, PurchaseInvoiceError> {
        let invoice_number = invoice_number.into().trim().to_string();
        if invoice_number.is_empty() {
            return Err(PurchaseInvoiceError::NomorKosong);
        }
        if invoice_number.chars().count() > MAX_NUMBER_LEN {
            return Err(PurchaseInvoiceError::NomorTerlaluPanjang);
        }

        let zero = BigDecimal::from(0);
        for amount in [&total_amount, &tax_amount] {
            if amount < &zero {
                return Err(PurchaseInvoiceError::NominalNegatif);
            }
        }

        let now = Timestamp::now();
        Ok(Self {
            id: Uuid::now_v7(),
            purchase_order_id,
            supplier_id,
            invoice_number,
            issue_date,
            due_date,
            status: STATUS_PENDING.to_string(),
            total_amount,
            tax_amount,
            notes,
            created_by,
            created_at: now,
            updated_at: now,
        })
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PurchaseInvoiceError {
    #[error("nomor invoice wajib diisi")]
    NomorKosong,
    #[error("nomor invoice melebihi panjang maksimum")]
    NomorTerlaluPanjang,
    #[error("nominal tidak boleh negatif")]
    NominalNegatif,
}
