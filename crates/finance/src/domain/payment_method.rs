use jiff::Timestamp;
use uuid::Uuid;

pub const MAX_CODE_LEN: usize = 50;
pub const MAX_NAME_LEN: usize = 255;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentMethod {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl PaymentMethod {
    pub fn new(
        code: impl Into<String>,
        name: impl Into<String>,
        description: Option<String>,
    ) -> Result<Self, PaymentMethodError> {
        let (code, name, description) = normalize_fields(code, name, description)?;

        let now = Timestamp::now();
        Ok(Self {
            id: Uuid::now_v7(),
            code,
            name,
            description,
            is_active: true,
            created_at: now,
            updated_at: now,
        })
    }

    /// Mengubah metode pembayaran. `is_active` ikut diubah agar bisa
    /// diaktifkan lagi.
    pub fn update(
        &mut self,
        code: impl Into<String>,
        name: impl Into<String>,
        description: Option<String>,
        is_active: bool,
    ) -> Result<(), PaymentMethodError> {
        let (code, name, description) = normalize_fields(code, name, description)?;

        self.code = code;
        self.name = name;
        self.description = description;
        self.is_active = is_active;
        self.updated_at = Timestamp::now();

        Ok(())
    }
}

fn normalize_fields(
    code: impl Into<String>,
    name: impl Into<String>,
    description: Option<String>,
) -> Result<(String, String, Option<String>), PaymentMethodError> {
    let code = code.into().trim().to_string();
    if code.is_empty() || code.chars().count() > MAX_CODE_LEN {
        return Err(PaymentMethodError::InvalidCode);
    }
    let name = name.into().trim().to_string();
    if name.is_empty() || name.chars().count() > MAX_NAME_LEN {
        return Err(PaymentMethodError::InvalidName);
    }
    let description = description
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty());

    Ok((code, name, description))
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PaymentMethodError {
    #[error("kode metode pembayaran tidak valid")]
    InvalidCode,
    #[error("nama metode pembayaran tidak valid")]
    InvalidName,
}
