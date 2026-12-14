use bigdecimal::BigDecimal;
use jiff::{Timestamp, civil::Date};
use uuid::Uuid;

pub const STATUS_DRAFT: &str = "draft";
pub const STATUS_POSTED: &str = "posted";

/// Retur pembelian ke supplier atas satu tagihan.
///
/// Stok berkurang dan jurnal pembalik dibuat saat posting, bukan saat retur
/// dibuat.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct PurchaseReturn {
    pub id: Uuid,
    pub return_number: String,
    pub return_date: Date,
    pub purchase_invoice_id: Uuid,
    pub supplier_id: Uuid,
    pub warehouse_id: Uuid,
    pub status: String,
    pub subtotal: BigDecimal,
    pub tax_amount: BigDecimal,
    pub total_amount: BigDecimal,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
    pub posted_by: Option<Uuid>,
    pub posted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl PurchaseReturn {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        return_number: impl Into<String>,
        return_date: Date,
        purchase_invoice_id: Uuid,
        supplier_id: Uuid,
        warehouse_id: Uuid,
        subtotal: BigDecimal,
        tax_amount: BigDecimal,
        notes: Option<String>,
        created_by: Option<Uuid>,
    ) -> Result<Self, PurchaseReturnError> {
        let return_number = return_number.into().trim().to_string();
        if return_number.is_empty() {
            return Err(PurchaseReturnError::NomorKosong);
        }

        let zero = BigDecimal::from(0);
        if subtotal < zero {
            return Err(PurchaseReturnError::NominalNegatif);
        }
        if tax_amount < zero {
            return Err(PurchaseReturnError::NominalNegatif);
        }

        let total_amount = subtotal.clone() + tax_amount.clone();
        let now = Timestamp::now();
        Ok(Self {
            id: Uuid::now_v7(),
            return_number,
            return_date,
            purchase_invoice_id,
            supplier_id,
            warehouse_id,
            status: STATUS_DRAFT.to_string(),
            subtotal,
            tax_amount,
            total_amount,
            notes,
            created_by,
            posted_by: None,
            posted_at: None,
            created_at: now,
            updated_at: now,
        })
    }

    /// Tandai retur sudah diposting.
    pub fn post(
        &mut self,
        user_id: Option<Uuid>,
        at: Timestamp,
    ) -> Result<(), PurchaseReturnError> {
        if self.status != STATUS_DRAFT {
            return Err(PurchaseReturnError::SudahDiposting);
        }
        self.status = STATUS_POSTED.to_string();
        self.posted_by = user_id;
        self.posted_at = Some(at);
        self.updated_at = at;
        Ok(())
    }
}

/// Satu baris retur pembelian.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct PurchaseReturnItem {
    pub id: Uuid,
    pub purchase_return_id: Uuid,
    pub product_id: Uuid,
    pub quantity: BigDecimal,
    pub unit_price: BigDecimal,
    pub total_price: BigDecimal,
}

impl PurchaseReturnItem {
    pub fn new(
        purchase_return_id: Uuid,
        product_id: Uuid,
        quantity: BigDecimal,
        unit_price: BigDecimal,
    ) -> Result<Self, PurchaseReturnItemError> {
        if quantity <= 0 {
            return Err(PurchaseReturnItemError::JumlahTidakValid);
        }
        let zero = BigDecimal::from(0);
        if unit_price < zero {
            return Err(PurchaseReturnItemError::HargaNegatif);
        }

        let total_price = unit_price.clone() * quantity.clone();
        Ok(Self {
            id: Uuid::now_v7(),
            purchase_return_id,
            product_id,
            quantity,
            unit_price,
            total_price,
        })
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PurchaseReturnError {
    #[error("nomor retur wajib diisi")]
    NomorKosong,
    #[error("nominal tidak boleh negatif")]
    NominalNegatif,
    #[error("retur sudah diposting")]
    SudahDiposting,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PurchaseReturnItemError {
    #[error("jumlah minimal 1")]
    JumlahTidakValid,
    #[error("harga satuan tidak boleh negatif")]
    HargaNegatif,
}
