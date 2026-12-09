use crate::domain::{product_supplier::ProductSupplier, supplier::Supplier};
use crate::infrastructure::models::{ProductSupplierRow, SupplierRow};
use shared::{error::AppError, time_conv::sql_to_ts};
use uuid::Uuid;

impl TryFrom<SupplierRow> for Supplier {
    type Error = AppError;
    fn try_from(row: SupplierRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id supplier tidak valid")))?,
            code: row.code,
            name: row.name,
            contact_person: row.contact_person,
            email: row.email,
            phone: row.phone,
            address: row.address,
            is_active: row.is_active,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

impl TryFrom<ProductSupplierRow> for ProductSupplier {
    type Error = AppError;
    fn try_from(row: ProductSupplierRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id).map_err(|_| {
                AppError::Internal(anyhow::anyhow!("id product supplier tidak valid"))
            })?,
            product_id: Uuid::parse_str(&row.product_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("product id tidak valid")))?,
            supplier_id: Uuid::parse_str(&row.supplier_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("supplier id tidak valid")))?,
            lead_time_days: row.lead_time_days,
            min_order_quantity: row.min_order_quantity,
            preferred_price: row.preferred_price,
            is_active: row.is_active,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}
