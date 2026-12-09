use jiff::Timestamp;
use uuid::Uuid;

pub const MAX_REFERENCE_LEN: usize = 100;
pub const STATUS_PENDING: &str = "pending";

/// Penerimaan barang dari supplier untuk satu pesanan pembelian.
///
/// Kolom `received_at` belum dipakai karena alur penerimaan (tambah stok dan
/// jurnal) belum masuk slice ini.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoodsReceipt {
    pub id: Uuid,
    pub purchase_order_id: Uuid,
    pub reference_number: String,
    pub warehouse_id: Uuid,
    pub received_by: Option<Uuid>,
    pub status: String,
    pub notes: Option<String>,
    pub created_at: Timestamp,
}

impl GoodsReceipt {
    pub fn new(
        purchase_order_id: Uuid,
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
            reference_number,
            warehouse_id,
            received_by,
            status: STATUS_PENDING.to_string(),
            notes,
            created_at: Timestamp::now(),
        })
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum GoodsReceiptError {
    #[error("nomor referensi wajib diisi")]
    ReferenceKosong,
    #[error("nomor referensi melebihi panjang maksimum")]
    ReferenceTerlaluPanjang,
}
