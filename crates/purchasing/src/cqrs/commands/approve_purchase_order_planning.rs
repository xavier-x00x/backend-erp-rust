use crate::{
    domain::{
        purchase_order::PurchaseOrder, purchase_order_item::PurchaseOrderItem,
        purchase_order_planning::PurchaseOrderPlanning,
    },
    ports::{
        product_supplier_repository::ProductSupplierRepository,
        purchase_order_item_repository::PurchaseOrderItemRepository,
        purchase_order_planning_repository::PurchaseOrderPlanningRepository,
        purchase_order_repository::PurchaseOrderRepository,
    },
};
use bigdecimal::BigDecimal;
use jiff::Timestamp;
use shared::error::AppError;
use uuid::Uuid;

pub struct ApprovePlanningCommand {
    pub id: Uuid,
    pub order_qty: Option<BigDecimal>,
    pub user_id: Option<Uuid>,
}

pub struct ApprovePlanningHandler<'a> {
    plannings: &'a dyn PurchaseOrderPlanningRepository,
    orders: &'a dyn PurchaseOrderRepository,
    order_items: &'a dyn PurchaseOrderItemRepository,
    product_suppliers: &'a dyn ProductSupplierRepository,
}

impl<'a> ApprovePlanningHandler<'a> {
    pub fn new(
        plannings: &'a dyn PurchaseOrderPlanningRepository,
        orders: &'a dyn PurchaseOrderRepository,
        order_items: &'a dyn PurchaseOrderItemRepository,
        product_suppliers: &'a dyn ProductSupplierRepository,
    ) -> Self {
        Self {
            plannings,
            orders,
            order_items,
            product_suppliers,
        }
    }

    /// Setujui rekomendasi lalu buat satu PO draft untuk suppliernya.
    pub async fn handle(
        &self,
        cmd: ApprovePlanningCommand,
    ) -> Result<PurchaseOrderPlanning, AppError> {
        let mut planning = self
            .plannings
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("perencanaan PO tidak ditemukan"))?;

        if let Some(order_qty) = cmd.order_qty {
            planning
                .set_order_qty(order_qty)
                .map_err(|err| AppError::conflict(err.to_string()))?;
        }

        let link = self
            .product_suppliers
            .find_by_id(planning.product_supplier_id)
            .await?
            .ok_or_else(|| AppError::not_found("hubungan produk-supplier tidak ditemukan"))?;

        let unit_price = link.preferred_price.unwrap_or_else(|| BigDecimal::from(0));
        let total_price = unit_price.clone() * planning.order_qty.clone();

        let order = PurchaseOrder::new(
            link.supplier_id,
            format!("PO/{}", Uuid::now_v7()),
            total_price.clone(),
            BigDecimal::from(0),
            BigDecimal::from(0),
            Some(format!("Dari perencanaan {}", planning.id)),
            cmd.user_id,
            None,
            None,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        self.orders.create(&order).await?;

        let item = PurchaseOrderItem::new(
            order.id,
            planning.product_id,
            planning.order_qty.clone(),
            unit_price,
            BigDecimal::from(0),
            BigDecimal::from(0),
            total_price,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;
        self.order_items.create(&item).await?;

        planning
            .approve(cmd.user_id, order.id, Timestamp::now())
            .map_err(|err| AppError::conflict(err.to_string()))?;

        self.plannings.update(&planning).await?;

        Ok(planning)
    }
}
