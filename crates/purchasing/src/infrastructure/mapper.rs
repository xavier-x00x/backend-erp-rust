use crate::domain::supplier::Supplier;
use crate::infrastructure::models::SupplierRow;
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
