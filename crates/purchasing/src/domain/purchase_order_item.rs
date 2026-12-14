use bigdecimal::BigDecimal;
use uuid::Uuid;

/// Satu baris pesanan pembelian.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchaseOrderItem {
    pub id: Uuid,
    pub purchase_order_id: Uuid,
    pub product_id: Uuid,
    pub quantity: BigDecimal,
    pub unit_price: BigDecimal,
    pub discount_percent: BigDecimal,
    pub tax_rate: BigDecimal,
    pub total_price: BigDecimal,
    pub received_quantity: BigDecimal,
}

impl PurchaseOrderItem {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        purchase_order_id: Uuid,
        product_id: Uuid,
        quantity: BigDecimal,
        unit_price: BigDecimal,
        discount_percent: BigDecimal,
        tax_rate: BigDecimal,
        total_price: BigDecimal,
    ) -> Result<Self, PurchaseOrderItemError> {
        if quantity <= 0 {
            return Err(PurchaseOrderItemError::JumlahTidakValid);
        }

        let zero = BigDecimal::from(0);
        let hundred = BigDecimal::from(100);

        if unit_price < zero {
            return Err(PurchaseOrderItemError::HargaNegatif);
        }
        if discount_percent < zero || discount_percent > hundred {
            return Err(PurchaseOrderItemError::DiskonTidakValid);
        }
        if tax_rate < zero || tax_rate > hundred {
            return Err(PurchaseOrderItemError::PajakTidakValid);
        }
        if total_price < zero {
            return Err(PurchaseOrderItemError::TotalNegatif);
        }

        Ok(Self {
            id: Uuid::now_v7(),
            purchase_order_id,
            product_id,
            quantity,
            unit_price,
            discount_percent,
            tax_rate,
            total_price,
            received_quantity: BigDecimal::from(0),
        })
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PurchaseOrderItemError {
    #[error("jumlah minimal 1")]
    JumlahTidakValid,
    #[error("harga satuan tidak boleh negatif")]
    HargaNegatif,
    #[error("diskon harus 0 sampai 100")]
    DiskonTidakValid,
    #[error("tarif pajak harus 0 sampai 100")]
    PajakTidakValid,
    #[error("total harga tidak boleh negatif")]
    TotalNegatif,
}
