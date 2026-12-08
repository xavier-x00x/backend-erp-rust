//! Konversi model database ke entity domain.

use shared::{error::AppError, time_conv::sql_to_ts};
use uuid::Uuid;

use crate::{domain::brand::Brand, infrastructure::models::BrandRow};

impl TryFrom<BrandRow> for Brand {
    type Error = AppError;

    fn try_from(row: BrandRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id brand tidak valid")))?,
            name: row.name,
            description: row.description,
            is_active: row.is_active,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}
