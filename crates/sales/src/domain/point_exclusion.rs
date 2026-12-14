//! Entity `PointExclusion` dan aturan bisnisnya.

use jiff::Timestamp;
use uuid::Uuid;

pub const MAX_REASON_LEN: usize = 255;
pub const MAX_TARGET_NAME_LEN: usize = 255;
pub const MAX_STORE_NAME_LEN: usize = 150;

pub const TARGET_PRODUCT: &str = "PRODUCT";
pub const TARGET_CATEGORY: &str = "CATEGORY";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PointExclusion {
    pub id: Uuid,
    pub store_id: Option<Uuid>,
    pub store_name: Option<String>,
    pub target_type: String,
    pub target_id: Uuid,
    pub target_name: Option<String>,
    pub reason: Option<String>,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl PointExclusion {
    pub fn new(
        store_id: Option<Uuid>,
        store_name: Option<String>,
        target_type: impl Into<String>,
        target_id: Uuid,
        target_name: Option<String>,
        reason: Option<String>,
    ) -> Result<Self, PointExclusionError> {
        let target_type = target_type.into().trim().to_uppercase();
        if target_type != TARGET_PRODUCT && target_type != TARGET_CATEGORY {
            return Err(PointExclusionError::InvalidTargetType);
        }
        let store_name = normalize_optional(
            store_name,
            MAX_STORE_NAME_LEN,
            PointExclusionError::StoreNameTooLong,
        )?;
        let target_name = normalize_optional(
            target_name,
            MAX_TARGET_NAME_LEN,
            PointExclusionError::TargetNameTooLong,
        )?;
        let reason =
            normalize_optional(reason, MAX_REASON_LEN, PointExclusionError::ReasonTooLong)?;

        let now = Timestamp::now();
        Ok(Self {
            id: Uuid::now_v7(),
            store_id,
            store_name,
            target_type,
            target_id,
            target_name,
            reason,
            is_active: true,
            created_at: now,
            updated_at: now,
        })
    }

    pub fn deactivate(&mut self) {
        self.is_active = false;
        self.updated_at = Timestamp::now();
    }
}

fn normalize_optional(
    value: Option<String>,
    max: usize,
    too_long: PointExclusionError,
) -> Result<Option<String>, PointExclusionError> {
    let value = value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty());
    if let Some(value) = &value
        && value.chars().count() > max
    {
        return Err(too_long);
    }
    Ok(value)
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PointExclusionError {
    #[error("tipe target tidak valid (PRODUCT/CATEGORY)")]
    InvalidTargetType,
    #[error("nama toko maksimal {MAX_STORE_NAME_LEN} karakter")]
    StoreNameTooLong,
    #[error("nama target maksimal {MAX_TARGET_NAME_LEN} karakter")]
    TargetNameTooLong,
    #[error("alasan maksimal {MAX_REASON_LEN} karakter")]
    ReasonTooLong,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buat_point_exclusion_valid() {
        let pe = PointExclusion::new(
            None,
            None,
            "product",
            Uuid::now_v7(),
            Some("Produk A".into()),
            Some("Subsidi".into()),
        )
        .expect("valid");
        assert_eq!(pe.target_type, TARGET_PRODUCT);
        assert!(pe.is_active);
    }

    #[test]
    fn tolak_target_type_tidak_valid() {
        let err = PointExclusion::new(None, None, "OTHER", Uuid::now_v7(), None, None)
            .expect_err("harus ditolak");
        assert_eq!(err, PointExclusionError::InvalidTargetType);
    }
}
