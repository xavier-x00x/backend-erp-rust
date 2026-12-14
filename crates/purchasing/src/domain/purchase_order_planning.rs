use bigdecimal::BigDecimal;
use jiff::Timestamp;
use uuid::Uuid;

pub const STATUS_PENDING: &str = "PENDING";
pub const STATUS_APPROVED: &str = "APPROVED";
pub const STATUS_IGNORED: &str = "IGNORED";

/// Rekomendasi pemesanan untuk satu hubungan produk-supplier.
///
/// Dibuat oleh perhitungan reorder point, lalu diputuskan staf: disetujui
/// (menjadi PO) atau diabaikan.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct PurchaseOrderPlanning {
    pub id: Uuid,
    pub store_id: Option<Uuid>,
    pub product_id: Uuid,
    pub product_supplier_id: Uuid,
    pub supplier_id: Uuid,
    pub current_stock: BigDecimal,
    pub safety_stock: BigDecimal,
    pub reorder_point: BigDecimal,
    pub average_daily_sales: BigDecimal,
    pub lead_time_days: i32,
    pub recommended_order_qty: BigDecimal,
    pub order_qty: BigDecimal,
    pub status: String,
    pub processed_by: Option<Uuid>,
    pub processed_at: Option<Timestamp>,
    pub purchase_order_id: Option<Uuid>,
    pub calculated_date: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl PurchaseOrderPlanning {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        store_id: Option<Uuid>,
        product_id: Uuid,
        product_supplier_id: Uuid,
        supplier_id: Uuid,
        current_stock: BigDecimal,
        safety_stock: BigDecimal,
        reorder_point: BigDecimal,
        average_daily_sales: BigDecimal,
        lead_time_days: i32,
        recommended_order_qty: BigDecimal,
        calculated_date: Timestamp,
    ) -> Result<Self, PurchaseOrderPlanningError> {
        if current_stock < 0 {
            return Err(PurchaseOrderPlanningError::StokNegatif);
        }
        if recommended_order_qty < 0 {
            return Err(PurchaseOrderPlanningError::JumlahNegatif);
        }
        if lead_time_days < 0 {
            return Err(PurchaseOrderPlanningError::LeadTimeNegatif);
        }

        let now = Timestamp::now();
        Ok(Self {
            id: Uuid::now_v7(),
            store_id,
            product_id,
            product_supplier_id,
            supplier_id,
            current_stock: current_stock.with_scale(3),
            safety_stock: safety_stock.with_scale(3),
            reorder_point: reorder_point.with_scale(3),
            average_daily_sales: average_daily_sales.with_scale(3),
            lead_time_days,
            recommended_order_qty: recommended_order_qty.with_scale(3),
            order_qty: recommended_order_qty.with_scale(3),
            status: STATUS_PENDING.to_string(),
            processed_by: None,
            processed_at: None,
            purchase_order_id: None,
            calculated_date,
            created_at: now,
            updated_at: now,
        })
    }

    /// Ubah jumlah pesanan selama masih menunggu keputusan.
    pub fn set_order_qty(
        &mut self,
        order_qty: BigDecimal,
    ) -> Result<(), PurchaseOrderPlanningError> {
        if self.status != STATUS_PENDING {
            return Err(PurchaseOrderPlanningError::SudahDiproses);
        }
        if order_qty < 1 {
            return Err(PurchaseOrderPlanningError::JumlahNegatif);
        }
        self.order_qty = order_qty.with_scale(3);
        self.updated_at = Timestamp::now();
        Ok(())
    }

    /// Setujui rekomendasi dan tautkan ke PO yang dibuat.
    pub fn approve(
        &mut self,
        user_id: Option<Uuid>,
        purchase_order_id: Uuid,
        at: Timestamp,
    ) -> Result<(), PurchaseOrderPlanningError> {
        if self.status != STATUS_PENDING {
            return Err(PurchaseOrderPlanningError::SudahDiproses);
        }
        self.status = STATUS_APPROVED.to_string();
        self.processed_by = user_id;
        self.processed_at = Some(at);
        self.purchase_order_id = Some(purchase_order_id);
        self.updated_at = at;
        Ok(())
    }

    /// Abaikan rekomendasi tanpa membuat PO.
    pub fn ignore(
        &mut self,
        user_id: Option<Uuid>,
        at: Timestamp,
    ) -> Result<(), PurchaseOrderPlanningError> {
        if self.status != STATUS_PENDING {
            return Err(PurchaseOrderPlanningError::SudahDiproses);
        }
        self.status = STATUS_IGNORED.to_string();
        self.processed_by = user_id;
        self.processed_at = Some(at);
        self.updated_at = at;
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PurchaseOrderPlanningError {
    #[error("stok tidak boleh negatif")]
    StokNegatif,
    #[error("jumlah pesanan minimal 1")]
    JumlahNegatif,
    #[error("lead time tidak boleh negatif")]
    LeadTimeNegatif,
    #[error("perencanaan sudah diproses")]
    SudahDiproses,
}
