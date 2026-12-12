use jiff::Timestamp;
use uuid::Uuid;

pub const MAX_NAME_LEN: usize = 100;
pub const MAX_DESCRIPTION_LEN: usize = 65535;

/// Kategori komoditas yang disuplai vendor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupplierCategory {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl SupplierCategory {
    pub fn new(
        name: impl Into<String>,
        description: Option<String>,
    ) -> Result<Self, SupplierCategoryError> {
        let name = normalize(name.into(), MAX_NAME_LEN)?;
        let description = optional(description);
        let now = Timestamp::now();
        Ok(Self {
            id: Uuid::now_v7(),
            name,
            description,
            is_active: true,
            created_at: now,
            updated_at: now,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        name: impl Into<String>,
        description: Option<String>,
        is_active: bool,
    ) -> Result<(), SupplierCategoryError> {
        let name = normalize(name.into(), MAX_NAME_LEN)?;
        self.name = name;
        self.description = optional(description);
        self.is_active = is_active;
        self.updated_at = Timestamp::now();
        Ok(())
    }
}

pub(crate) fn normalize(value: String, max: usize) -> Result<String, SupplierCategoryError> {
    let value = value.trim().to_string();
    if value.is_empty() {
        return Err(SupplierCategoryError::Empty);
    }
    if value.chars().count() > max {
        return Err(SupplierCategoryError::TooLong);
    }
    Ok(value)
}

fn optional(value: Option<String>) -> Option<String> {
    value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum SupplierCategoryError {
    #[error("nama kategori wajib diisi")]
    Empty,
    #[error("melebihi panjang maksimum")]
    TooLong,
}
