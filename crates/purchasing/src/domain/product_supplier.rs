use bigdecimal::BigDecimal;
use jiff::Timestamp;
use uuid::Uuid;

pub const DEFAULT_LEAD_TIME_DAYS: i32 = 7;
pub const DEFAULT_MIN_ORDER_QUANTITY: i64 = 1;

/// Hubungan antara produk dan supplier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductSupplier {
    pub id: Uuid,
    pub product_id: Uuid,
    pub supplier_id: Uuid,
    pub lead_time_days: i32,
    pub min_order_quantity: BigDecimal,
    pub preferred_price: Option<BigDecimal>,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ProductSupplier {
    pub fn new(
        product_id: Uuid,
        supplier_id: Uuid,
        lead_time_days: Option<i32>,
        min_order_quantity: Option<BigDecimal>,
        preferred_price: Option<BigDecimal>,
    ) -> Result<Self, ProductSupplierError> {
        let lead_time_days = lead_time_days.unwrap_or(DEFAULT_LEAD_TIME_DAYS);
        if lead_time_days < 0 {
            return Err(ProductSupplierError::LeadTimeNegatif);
        }

        let min_order_quantity =
            min_order_quantity.unwrap_or_else(|| BigDecimal::from(DEFAULT_MIN_ORDER_QUANTITY));
        if min_order_quantity < 1 {
            return Err(ProductSupplierError::MinOrderTidakValid);
        }

        let zero = BigDecimal::from(0);
        if preferred_price.as_ref().is_some_and(|price| price < &zero) {
            return Err(ProductSupplierError::HargaNegatif);
        }

        let now = Timestamp::now();
        Ok(Self {
            id: Uuid::now_v7(),
            product_id,
            supplier_id,
            lead_time_days,
            min_order_quantity,
            preferred_price,
            is_active: true,
            created_at: now,
            updated_at: now,
        })
    }

    /// Mengubah hubungan produk-supplier. `is_active` ikut diubah agar bisa
    /// diaktifkan lagi.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        product_id: Uuid,
        supplier_id: Uuid,
        lead_time_days: Option<i32>,
        min_order_quantity: Option<BigDecimal>,
        preferred_price: Option<BigDecimal>,
        is_active: bool,
    ) -> Result<(), ProductSupplierError> {
        let lead_time_days = lead_time_days.unwrap_or(DEFAULT_LEAD_TIME_DAYS);
        if lead_time_days < 0 {
            return Err(ProductSupplierError::LeadTimeNegatif);
        }

        let min_order_quantity =
            min_order_quantity.unwrap_or_else(|| BigDecimal::from(DEFAULT_MIN_ORDER_QUANTITY));
        if min_order_quantity < 1 {
            return Err(ProductSupplierError::MinOrderTidakValid);
        }

        let zero = BigDecimal::from(0);
        if preferred_price.as_ref().is_some_and(|price| price < &zero) {
            return Err(ProductSupplierError::HargaNegatif);
        }

        self.product_id = product_id;
        self.supplier_id = supplier_id;
        self.lead_time_days = lead_time_days;
        self.min_order_quantity = min_order_quantity;
        self.preferred_price = preferred_price;
        self.is_active = is_active;
        self.updated_at = Timestamp::now();

        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ProductSupplierError {
    #[error("lead time tidak boleh negatif")]
    LeadTimeNegatif,
    #[error("jumlah pesanan minimum minimal 1")]
    MinOrderTidakValid,
    #[error("harga preferensi tidak boleh negatif")]
    HargaNegatif,
}
