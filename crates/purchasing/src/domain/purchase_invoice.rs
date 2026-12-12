use bigdecimal::BigDecimal;
use jiff::{Timestamp, civil::Date};
use uuid::Uuid;

pub const MAX_NUMBER_LEN: usize = 100;
pub const STATUS_PENDING: &str = "pending";
pub const STATUS_PAID: &str = "paid";

/// Tagihan dari supplier untuk satu pesanan pembelian.
///
/// Pembayaran hanya penuh: `paid_amount` menjadi sama dengan `total_amount`.
/// Kolom `payment_method` belum dipakai.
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
    pub paid_amount: BigDecimal,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
    pub paid_at: Option<Timestamp>,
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
            paid_amount: zero,
            notes,
            created_by,
            paid_at: None,
            created_at: now,
            updated_at: now,
        })
    }

    /// Bayar tagihan (penuh atau sebagian).
    pub fn pay(&mut self, amount: BigDecimal, at: Timestamp) -> Result<(), PurchaseInvoiceError> {
        self.pay_with_supplier_credit(amount, BigDecimal::from(0), at)
    }

    /// Bayar tagihan dengan kredit beban promo supplier.
    ///
    /// `amount` adalah kas yang dibayar, `credit` adalah potongan beban
    /// supplier yang sudah ditanggung toko saat promo. Total yang diakui
    /// adalah `amount + credit`.
    pub fn pay_with_supplier_credit(
        &mut self,
        amount: BigDecimal,
        credit: BigDecimal,
        at: Timestamp,
    ) -> Result<(), PurchaseInvoiceError> {
        if self.status == STATUS_PAID {
            return Err(PurchaseInvoiceError::SudahDibayar);
        }
        let zero = BigDecimal::from(0);
        if amount < zero || credit < zero {
            return Err(PurchaseInvoiceError::NominalNegatif);
        }
        if amount == zero && credit == zero {
            return Err(PurchaseInvoiceError::JumlahTidakValid);
        }
        let remaining = self.total_amount.clone() - self.paid_amount.clone();
        let applied = amount.clone() + credit.clone();
        if applied > remaining {
            return Err(PurchaseInvoiceError::MelebihiSisa);
        }

        self.paid_amount = self.paid_amount.clone() + applied;
        if self.paid_amount == self.total_amount {
            self.status = STATUS_PAID.to_string();
        }
        self.paid_at = Some(at);
        self.updated_at = at;
        Ok(())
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
    #[error("tagihan sudah dibayar")]
    SudahDibayar,
    #[error("jumlah pembayaran tidak valid")]
    JumlahTidakValid,
    #[error("jumlah pembayaran melebihi sisa tagihan")]
    MelebihiSisa,
}
