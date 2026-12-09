use jiff::Timestamp;
use uuid::Uuid;

pub const MAX_NAME_LEN: usize = 255;
pub const MAX_CODE_LEN: usize = 100;

/// Supplier atau pemasok barang masuk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Supplier {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub contact_person: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Supplier {
    pub fn new(
        code: impl Into<String>,
        name: impl Into<String>,
        contact_person: Option<String>,
        email: Option<String>,
        phone: Option<String>,
        address: Option<String>,
    ) -> Result<Self, SupplierError> {
        let code = normalize(code.into(), MAX_CODE_LEN)?;
        let name = normalize(name.into(), MAX_NAME_LEN)?;
        let now = Timestamp::now();
        Ok(Self {
            id: Uuid::now_v7(),
            code,
            name,
            contact_person: optional(contact_person),
            email: optional(email),
            phone: optional(phone),
            address: optional(address),
            is_active: true,
            created_at: now,
            updated_at: now,
        })
    }
}

fn normalize(value: String, max: usize) -> Result<String, SupplierError> {
    let value = value.trim().to_string();
    if value.is_empty() {
        return Err(SupplierError::Empty);
    }
    if value.chars().count() > max {
        return Err(SupplierError::TooLong);
    }
    Ok(value)
}

fn optional(value: Option<String>) -> Option<String> {
    value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum SupplierError {
    #[error("kode/nama wajib diisi")]
    Empty,
    #[error("melebihi panjang maksimum")]
    TooLong,
}
