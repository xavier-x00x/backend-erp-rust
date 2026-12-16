use bigdecimal::BigDecimal;
use jiff::{Timestamp, civil::Date};
use uuid::Uuid;

pub const MAX_REFERENCE_LEN: usize = 100;
pub const STATUS_DRAFT: &str = "draft";
pub const STATUS_APPROVED: &str = "approved";
pub const STATUS_PARTIALLY_RECEIVED: &str = "partially_received";
pub const STATUS_RECEIVED: &str = "received";
pub const NOTIFICATION_METHOD_EMAIL: &str = "EMAIL";
pub const NOTIFICATION_METHOD_WHATSAPP: &str = "WHATSAPP";
pub const NOTIFICATION_METHOD_NONE: &str = "NONE";
pub const NOTIFICATION_STATUS_NONE: &str = "NONE";
pub const NOTIFICATION_STATUS_PENDING: &str = "PENDING";
pub const NOTIFICATION_STATUS_SENT: &str = "SENT";
pub const NOTIFICATION_STATUS_FAILED: &str = "FAILED";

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
    pub warehouse_id: Option<Uuid>,
    pub notification_method: String,
    pub notification_status: String,
    pub sent_at: Option<Timestamp>,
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
        warehouse_id: Option<Uuid>,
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
            warehouse_id,
            notification_method: NOTIFICATION_METHOD_EMAIL.to_string(),
            notification_status: NOTIFICATION_STATUS_NONE.to_string(),
            sent_at: None,
            created_at: now,
            updated_at: now,
        })
    }

    /// Setujui PO yang masih draft dan antrekan notifikasi ke supplier.
    pub fn approve(&mut self, at: Timestamp) -> Result<(), PurchaseOrderError> {
        if self.status != STATUS_DRAFT {
            return Err(PurchaseOrderError::SudahDisetujui);
        }
        self.status = STATUS_APPROVED.to_string();
        self.notification_status = NOTIFICATION_STATUS_PENDING.to_string();
        self.updated_at = at;
        Ok(())
    }

    /// Tandai notifikasi PO berhasil dikirim.
    pub fn mark_notification_sent(&mut self, at: Timestamp) {
        self.notification_status = NOTIFICATION_STATUS_SENT.to_string();
        self.sent_at = Some(at);
        self.updated_at = at;
    }

    /// Tandai notifikasi PO gagal dikirim.
    pub fn mark_notification_failed(&mut self, at: Timestamp) {
        self.notification_status = NOTIFICATION_STATUS_FAILED.to_string();
        self.updated_at = at;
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
