use bigdecimal::BigDecimal;
use uuid::Uuid;

/// Satu baris penerimaan barang.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoodsReceiptItem {
    pub id: Uuid,
    pub goods_receipt_id: Uuid,
    pub product_id: Uuid,
    pub quantity: i32,
    pub unit_price: BigDecimal,
    pub total_price: BigDecimal,
}

impl GoodsReceiptItem {
    pub fn new(
        goods_receipt_id: Uuid,
        product_id: Uuid,
        quantity: i32,
        unit_price: BigDecimal,
        total_price: BigDecimal,
    ) -> Result<Self, GoodsReceiptItemError> {
        if quantity < 1 {
            return Err(GoodsReceiptItemError::JumlahTidakValid);
        }

        let zero = BigDecimal::from(0);
        if unit_price < zero {
            return Err(GoodsReceiptItemError::HargaNegatif);
        }
        if total_price < zero {
            return Err(GoodsReceiptItemError::TotalNegatif);
        }

        Ok(Self {
            id: Uuid::now_v7(),
            goods_receipt_id,
            product_id,
            quantity,
            unit_price,
            total_price,
        })
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum GoodsReceiptItemError {
    #[error("jumlah minimal 1")]
    JumlahTidakValid,
    #[error("harga satuan tidak boleh negatif")]
    HargaNegatif,
    #[error("total harga tidak boleh negatif")]
    TotalNegatif,
}
