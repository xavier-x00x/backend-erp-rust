use bigdecimal::BigDecimal;
use uuid::Uuid;

/// Satu baris tagihan supplier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchaseInvoiceItem {
    pub id: Uuid,
    pub purchase_invoice_id: Uuid,
    pub product_id: Uuid,
    pub quantity: BigDecimal,
    pub unit_price: BigDecimal,
    pub total_price: BigDecimal,
}

impl PurchaseInvoiceItem {
    pub fn new(
        purchase_invoice_id: Uuid,
        product_id: Uuid,
        quantity: BigDecimal,
        unit_price: BigDecimal,
        total_price: BigDecimal,
    ) -> Result<Self, PurchaseInvoiceItemError> {
        if quantity <= 0 {
            return Err(PurchaseInvoiceItemError::JumlahTidakValid);
        }

        let zero = BigDecimal::from(0);
        if unit_price < zero {
            return Err(PurchaseInvoiceItemError::HargaNegatif);
        }
        if total_price < zero {
            return Err(PurchaseInvoiceItemError::TotalNegatif);
        }

        Ok(Self {
            id: Uuid::now_v7(),
            purchase_invoice_id,
            product_id,
            quantity,
            unit_price,
            total_price,
        })
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PurchaseInvoiceItemError {
    #[error("jumlah minimal 1")]
    JumlahTidakValid,
    #[error("harga satuan tidak boleh negatif")]
    HargaNegatif,
    #[error("total harga tidak boleh negatif")]
    TotalNegatif,
}
