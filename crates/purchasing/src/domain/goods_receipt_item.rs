use bigdecimal::BigDecimal;
use uuid::Uuid;

/// Satu baris penerimaan barang.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoodsReceiptItem {
    pub id: Uuid,
    pub goods_receipt_id: Uuid,
    pub purchase_order_item_id: Option<Uuid>,
    pub product_id: Uuid,
    pub quantity: BigDecimal,
    pub rejected_quantity: BigDecimal,
    pub unit_price: BigDecimal,
    pub total_price: BigDecimal,
    pub reject_reason: Option<String>,
}

impl GoodsReceiptItem {
    pub fn new(
        goods_receipt_id: Uuid,
        product_id: Uuid,
        quantity: BigDecimal,
        unit_price: BigDecimal,
        total_price: BigDecimal,
    ) -> Result<Self, GoodsReceiptItemError> {
        Self::new_with_po_item(
            goods_receipt_id,
            None,
            product_id,
            quantity,
            BigDecimal::from(0),
            unit_price,
            total_price,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_with_po_item(
        goods_receipt_id: Uuid,
        purchase_order_item_id: Option<Uuid>,
        product_id: Uuid,
        quantity: BigDecimal,
        rejected_quantity: BigDecimal,
        unit_price: BigDecimal,
        total_price: BigDecimal,
        reject_reason: Option<String>,
    ) -> Result<Self, GoodsReceiptItemError> {
        if quantity <= 0 {
            return Err(GoodsReceiptItemError::JumlahTidakValid);
        }
        if rejected_quantity < 0 || rejected_quantity > quantity {
            return Err(GoodsReceiptItemError::JumlahDitolakTidakValid);
        }

        let zero = BigDecimal::from(0);
        if unit_price < zero {
            return Err(GoodsReceiptItemError::HargaNegatif);
        }
        if total_price < zero {
            return Err(GoodsReceiptItemError::TotalNegatif);
        }
        if rejected_quantity > 0
            && reject_reason
                .as_ref()
                .map(|value| value.trim().is_empty())
                .unwrap_or(true)
        {
            return Err(GoodsReceiptItemError::AlasanPenolakanWajib);
        }

        Ok(Self {
            id: Uuid::now_v7(),
            goods_receipt_id,
            purchase_order_item_id,
            product_id,
            quantity,
            rejected_quantity,
            unit_price,
            total_price,
            reject_reason,
        })
    }

    /// Jumlah barang yang diterima dalam kondisi baik.
    pub fn received_quantity(&self) -> BigDecimal {
        &self.quantity - &self.rejected_quantity
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum GoodsReceiptItemError {
    #[error("jumlah minimal 1")]
    JumlahTidakValid,
    #[error("jumlah ditolak tidak valid")]
    JumlahDitolakTidakValid,
    #[error("harga satuan tidak boleh negatif")]
    HargaNegatif,
    #[error("total harga tidak boleh negatif")]
    TotalNegatif,
    #[error("alasan penolakan wajib diisi bila ada barang ditolak")]
    AlasanPenolakanWajib,
}
