use crate::domain::customer::Customer;
use crate::domain::point_exclusion::PointExclusion;
use crate::domain::pos_invoice::{PosInvoice, PosInvoiceItem};
use crate::domain::pos_register::{PosRegister, PosRegisterStatus};
use crate::domain::pos_return::{PosReturn, PosReturnItem};
use crate::domain::pos_session::{PosSession, PosSessionStatus};
use crate::infrastructure::models::{
    CustomerRow, PointExclusionRow, PosInvoiceItemRow, PosInvoiceRow, PosRegisterRow,
    PosReturnItemRow, PosReturnRow, PosSessionRow,
};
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
            warehouse_id: Uuid::parse_str(&row.warehouse_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("warehouse_id tidak valid")))?,
            store_id: row
                .store_id
                .as_deref()
                .map(Uuid::parse_str)
                .transpose()
                .map_err(|_| AppError::Internal(anyhow::anyhow!("store_id tidak valid")))?,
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
            warehouse_id: Uuid::parse_str(&row.warehouse_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("warehouse_id tidak valid")))?,
            store_id: row
                .store_id
                .as_deref()
                .map(Uuid::parse_str)
                .transpose()
                .map_err(|_| AppError::Internal(anyhow::anyhow!("store_id tidak valid")))?,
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

impl TryFrom<PosInvoiceRow> for PosInvoice {
    type Error = AppError;

    fn try_from(row: PosInvoiceRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id invoice tidak valid")))?,
            pos_session_id: Uuid::parse_str(&row.pos_session_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("pos_session_id tidak valid")))?,
            customer_id: row
                .customer_id
                .map(|value| Uuid::parse_str(&value))
                .transpose()
                .map_err(|_| AppError::Internal(anyhow::anyhow!("customer_id tidak valid")))?,
            server_user_id: row
                .server_user_id
                .map(|value| Uuid::parse_str(&value))
                .transpose()
                .map_err(|_| AppError::Internal(anyhow::anyhow!("server_user_id tidak valid")))?,
            store_id: row
                .store_id
                .as_deref()
                .map(Uuid::parse_str)
                .transpose()
                .map_err(|_| AppError::Internal(anyhow::anyhow!("store_id tidak valid")))?,
            subtotal: row.subtotal,
            discount_amount: row.discount_amount,
            tax_amount: row.tax_amount,
            total_amount: row.total_amount,
            payment_method: row.payment_method,
            status: row.status,
            is_z_closed: row.is_z_closed,
            voided_by_id: row
                .voided_by_id
                .map(|value| Uuid::parse_str(&value))
                .transpose()
                .map_err(|_| AppError::Internal(anyhow::anyhow!("voided_by_id tidak valid")))?,
            void_reason: row.void_reason,
            voided_at: row.voided_at.map(sql_to_ts).transpose()?,
            created_at: sql_to_ts(row.created_at)?,
        })
    }
}

impl TryFrom<PosReturnRow> for PosReturn {
    type Error = AppError;

    fn try_from(row: PosReturnRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id retur tidak valid")))?,
            pos_session_id: Uuid::parse_str(&row.pos_session_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("pos_session_id tidak valid")))?,
            customer_id: row
                .customer_id
                .map(|value| Uuid::parse_str(&value))
                .transpose()
                .map_err(|_| AppError::Internal(anyhow::anyhow!("customer_id tidak valid")))?,
            store_id: row
                .store_id
                .as_deref()
                .map(Uuid::parse_str)
                .transpose()
                .map_err(|_| AppError::Internal(anyhow::anyhow!("store_id tidak valid")))?,
            pos_invoice_id: Uuid::parse_str(row.pos_invoice_id.as_deref().ok_or_else(|| {
                AppError::Internal(anyhow::anyhow!("pos_invoice_id retur kosong"))
            })?)
            .map_err(|_| AppError::Internal(anyhow::anyhow!("pos_invoice_id tidak valid")))?,
            reason: row.reason,
            total_amount: row.total_amount,
            status: row.status,
            created_at: sql_to_ts(row.created_at)?,
        })
    }
}

impl TryFrom<PosReturnItemRow> for PosReturnItem {
    type Error = AppError;

    fn try_from(row: PosReturnItemRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id baris retur tidak valid")))?,
            pos_return_id: Uuid::parse_str(&row.pos_return_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("pos_return_id tidak valid")))?,
            product_id: Uuid::parse_str(&row.product_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("product_id tidak valid")))?,
            quantity: row.quantity,
            refund_amount: row.refund_amount,
        })
    }
}

impl TryFrom<PosInvoiceItemRow> for PosInvoiceItem {
    type Error = AppError;

    fn try_from(row: PosInvoiceItemRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id baris invoice tidak valid")))?,
            pos_invoice_id: Uuid::parse_str(&row.pos_invoice_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("pos_invoice_id tidak valid")))?,
            product_id: Uuid::parse_str(&row.product_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("product_id tidak valid")))?,
            quantity: row.quantity,
            unit_price: row.unit_price,
            total_price: row.total_price,
        })
    }
}

impl TryFrom<PointExclusionRow> for PointExclusion {
    type Error = AppError;

    fn try_from(row: PointExclusionRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id).map_err(|_| {
                AppError::Internal(anyhow::anyhow!("id point exclusion tidak valid"))
            })?,
            store_id: row
                .store_id
                .as_deref()
                .map(Uuid::parse_str)
                .transpose()
                .map_err(|_| AppError::Internal(anyhow::anyhow!("store_id tidak valid")))?,
            store_name: row.store_name,
            target_type: row.target_type,
            target_id: Uuid::parse_str(&row.target_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("target_id tidak valid")))?,
            target_name: row.target_name,
            reason: row.reason,
            is_active: row.is_active,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}
