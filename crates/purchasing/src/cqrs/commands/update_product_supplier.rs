//! Command untuk memperbarui hubungan produk-supplier.

use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::product_supplier::ProductSupplier,
    ports::product_supplier_repository::ProductSupplierRepository,
};

/// Niat memperbarui hubungan produk-supplier.
///
/// Field `None` berarti "pakai nilai lama". `preferred_price` yang
/// bernilai `Some(None)` berarti "kosongkan".
pub struct UpdateProductSupplierCommand {
    pub id: Uuid,
    pub product_id: Option<Uuid>,
    pub supplier_id: Option<Uuid>,
    pub lead_time_days: Option<i32>,
    pub min_order_quantity: Option<BigDecimal>,
    pub preferred_price: Option<Option<BigDecimal>>,
    pub is_active: Option<bool>,
}

/// Penanganan command ubah hubungan produk-supplier.
pub struct UpdateProductSupplierHandler<'a> {
    repo: &'a dyn ProductSupplierRepository,
}

impl<'a> UpdateProductSupplierHandler<'a> {
    pub fn new(repo: &'a dyn ProductSupplierRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: UpdateProductSupplierCommand,
    ) -> Result<ProductSupplier, AppError> {
        let mut item = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("hubungan produk-supplier tidak ditemukan"))?;

        let product_id = cmd.product_id.unwrap_or(item.product_id);
        let supplier_id = cmd.supplier_id.unwrap_or(item.supplier_id);
        let lead_time_days = cmd.lead_time_days.unwrap_or(item.lead_time_days);
        let min_order_quantity = cmd
            .min_order_quantity
            .unwrap_or_else(|| item.min_order_quantity.clone());
        let preferred_price = cmd
            .preferred_price
            .unwrap_or_else(|| item.preferred_price.clone());
        let is_active = cmd.is_active.unwrap_or(item.is_active);

        item.update(
            product_id,
            supplier_id,
            Some(lead_time_days),
            Some(min_order_quantity),
            preferred_price,
            is_active,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.update(&item).await?;

        Ok(item)
    }
}
