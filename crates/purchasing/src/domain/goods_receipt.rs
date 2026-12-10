use jiff::Timestamp;
use uuid::Uuid;

pub const MAX_REFERENCE_LEN: usize = 100;
pub const STATUS_PENDING: &str = "pending";
pub const STATUS_RECEIVED: &str = "received";

/// Penerimaan barang dari supplier.
///
/// Bila `purchase_order_id` kosong, penerimaan bersifat langsung (tanpa PO)
/// dan wajib punya `supplier_id`.
///
/// Stok dan jurnal hanya berubah lewat posting, bukan saat penerimaan dibuat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoodsReceipt {
    pub id: Uuid,
    pub purchase_order_id: Option<Uuid>,
    pub supplier_id: Option<Uuid>,
    pub reference_number: String,
    pub warehouse_id: Uuid,
    pub received_by: Option<Uuid>,
    pub status: String,
    pub notes: Option<String>,
    pub received_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub is_over_received_override: bool,
    pub override_approved_by: Option<Uuid>,
}

impl GoodsReceipt {
    pub fn new(
        purchase_order_id: Uuid,
        reference_number: impl Into<String>,
        warehouse_id: Uuid,
        received_by: Option<Uuid>,
        notes: Option<String>,
    ) -> Result<Self, GoodsReceiptError> {
        Self::build(
            Some(purchase_order_id),
            None,
            reference_number,
            warehouse_id,
            received_by,
            notes,
        )
    }

    /// Penerimaan langsung tanpa purchase order.
    pub fn new_direct(
        supplier_id: Uuid,
        reference_number: impl Into<String>,
        warehouse_id: Uuid,
        received_by: Option<Uuid>,
        notes: Option<String>,
    ) -> Result<Self, GoodsReceiptError> {
        Self::build(
            None,
            Some(supplier_id),
            reference_number,
            warehouse_id,
            received_by,
            notes,
        )
    }

    fn build(
        purchase_order_id: Option<Uuid>,
        supplier_id: Option<Uuid>,
        reference_number: impl Into<String>,
        warehouse_id: Uuid,
        received_by: Option<Uuid>,
        notes: Option<String>,
    ) -> Result<Self, GoodsReceiptError> {
        let reference_number = reference_number.into().trim().to_string();
        if reference_number.is_empty() {
            return Err(GoodsReceiptError::ReferenceKosong);
        }
        if reference_number.chars().count() > MAX_REFERENCE_LEN {
            return Err(GoodsReceiptError::ReferenceTerlaluPanjang);
        }

        Ok(Self {
            id: Uuid::now_v7(),
            purchase_order_id,
            supplier_id,
            reference_number,
            warehouse_id,
            received_by,
            status: STATUS_PENDING.to_string(),
            notes,
            received_at: None,
            created_at: Timestamp::now(),
            is_over_received_override: false,
            override_approved_by: None,
        })
    }

    /// Tandai penerimaan sudah diposting.
    pub fn receive(&mut self, at: Timestamp) -> Result<(), GoodsReceiptError> {
        if self.status != STATUS_PENDING {
            return Err(GoodsReceiptError::SudahDiposting);
        }
        self.status = STATUS_RECEIVED.to_string();
        self.received_at = Some(at);
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum GoodsReceiptError {
    #[error("nomor referensi wajib diisi")]
    ReferenceKosong,
    #[error("nomor referensi melebihi panjang maksimum")]
    ReferenceTerlaluPanjang,
    #[error("penerimaan sudah diposting")]
    SudahDiposting,
}
