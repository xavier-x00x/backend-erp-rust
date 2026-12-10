use crate::domain::customer::Customer;
use crate::domain::pos_register::{PosRegister, PosRegisterStatus};
use crate::infrastructure::models::{CustomerRow, PosRegisterRow};
use shared::{error::AppError, time_conv::sql_to_ts};
use uuid::Uuid;

impl TryFrom<CustomerRow> for Customer {
    type Error = AppError;

    fn try_from(row: CustomerRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id customer tidak valid")))?,
            code: row.code,
            name: row.name,
            email: row.email,
            phone: row.phone,
            address: row.address,
            tax_id: row.tax_id,
            is_active: row.is_active,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

impl TryFrom<PosRegisterRow> for PosRegister {
    type Error = AppError;

    fn try_from(row: PosRegisterRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id register tidak valid")))?,
            name: row.name,
            code: row.code,
            status: PosRegisterStatus::parse(&row.status).map_err(|_| {
                AppError::Internal(anyhow::anyhow!("status register tidak dikenal"))
            })?,
            starting_cash: row.starting_cash,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}
