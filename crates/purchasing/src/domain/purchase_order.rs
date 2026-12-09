use bigdecimal::BigDecimal;
use jiff::{Timestamp, civil::Date};
use uuid::Uuid;

pub const MAX_REFERENCE_LEN: usize = 100;
pub const STATUS_DRAFT: &str = "draft";
pub const STATUS_APPROVED: &str = "approved";
pub const STATUS_PARTIALLY_RECEIVED: &str = "partially_received";
pub const STATUS_RECEIVED: &str = "received";

/// Pesanan pembelian ke supplier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchaseOrder {
    pub id: Uuid,
    pub supplier_id: Uuid,
    pub reference_number: String,
    pub status: String,
    pub total_amount: BigDecimal,
    pub tax_amount: BigDecimal,
    pub discount_amount: BigDecimal,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
    pub expected_delivery: Option<Date>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl PurchaseOrder {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        supplier_id: Uuid,
        reference_number: impl Into<String>,
        total_amount: BigDecimal,
        tax_amount: BigDecimal,
        discount_amount: BigDecimal,
        notes: Option<String>,
        created_by: Option<Uuid>,
        expected_delivery: Option<Date>,
    ) -> Result<Self, PurchaseOrderError> {
        let reference_number = reference_number.into().trim().to_string();
        if reference_number.is_empty() {
            return Err(PurchaseOrderError::ReferenceKosong);
        }
        if reference_number.chars().count() > MAX_REFERENCE_LEN {
            return Err(PurchaseOrderError::ReferenceTerlaluPanjang);
        }

        let zero = BigDecimal::from(0);
        for amount in [&total_amount, &tax_amount, &discount_amount] {
            if amount < &zero {
                return Err(PurchaseOrderError::NominalNegatif);
            }
        }

        let now = Timestamp::now();
        Ok(Self {
            id: Uuid::now_v7(),
            supplier_id,
            reference_number,
            status: STATUS_DRAFT.to_string(),
            total_amount,
            tax_amount,
            discount_amount,
            notes,
            created_by,
            expected_delivery,
            created_at: now,
            updated_at: now,
        })
    }

    /// Setujui PO yang masih draft.
    pub fn approve(&mut self, at: Timestamp) -> Result<(), PurchaseOrderError> {
        if self.status != STATUS_DRAFT {
            return Err(PurchaseOrderError::SudahDisetujui);
        }
        self.status = STATUS_APPROVED.to_string();
        self.updated_at = at;
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PurchaseOrderError {
    #[error("nomor referensi wajib diisi")]
    ReferenceKosong,
    #[error("nomor referensi melebihi panjang maksimum")]
    ReferenceTerlaluPanjang,
    #[error("nominal tidak boleh negatif")]
    NominalNegatif,
    #[error("pesanan sudah disetujui")]
    SudahDisetujui,
}
