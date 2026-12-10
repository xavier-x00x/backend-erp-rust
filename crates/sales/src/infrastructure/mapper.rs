use crate::domain::customer::Customer;
use crate::domain::pos_register::{PosRegister, PosRegisterStatus};
use crate::domain::pos_session::{PosSession, PosSessionStatus};
use crate::infrastructure::models::{CustomerRow, PosRegisterRow, PosSessionRow};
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

impl TryFrom<PosSessionRow> for PosSession {
    type Error = AppError;

    fn try_from(row: PosSessionRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id sesi tidak valid")))?,
            pos_register_id: Uuid::parse_str(&row.pos_register_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("pos_register_id tidak valid")))?,
            user_id: Uuid::parse_str(&row.user_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("user_id tidak valid")))?,
            start_time: sql_to_ts(row.start_time)?,
            end_time: row.end_time.map(sql_to_ts).transpose()?,
            start_cash: row.start_cash,
            expected_cash: row.expected_cash,
            end_cash: row.end_cash,
            cash_difference: row.cash_difference,
            status: PosSessionStatus::parse(&row.status)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("status sesi tidak dikenal")))?,
            z_report_generated: row.z_report_generated,
            created_at: sql_to_ts(row.created_at)?,
        })
    }
}
