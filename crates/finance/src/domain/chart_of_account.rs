use jiff::Timestamp;
use uuid::Uuid;

pub const MAX_CODE_LEN: usize = 50;
pub const MAX_NAME_LEN: usize = 255;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChartOfAccount {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub account_type: String,
    pub is_active: bool,
    pub parent_id: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ChartOfAccount {
    pub fn new(
        code: impl Into<String>,
        name: impl Into<String>,
        account_type: impl Into<String>,
        parent_id: Option<Uuid>,
    ) -> Result<Self, ChartOfAccountError> {
        let (code, name, account_type) = normalize_fields(code, name, account_type)?;

        let now = Timestamp::now();
        Ok(Self {
            id: Uuid::now_v7(),
            code,
            name,
            account_type,
            is_active: true,
            parent_id,
            created_at: now,
            updated_at: now,
        })
    }

    /// Mengubah akun. `is_active` ikut diubah agar bisa diaktifkan lagi.
    pub fn update(
        &mut self,
        code: impl Into<String>,
        name: impl Into<String>,
        account_type: impl Into<String>,
        parent_id: Option<Uuid>,
        is_active: bool,
    ) -> Result<(), ChartOfAccountError> {
        let (code, name, account_type) = normalize_fields(code, name, account_type)?;

        self.code = code;
        self.name = name;
        self.account_type = account_type;
        self.parent_id = parent_id;
        self.is_active = is_active;
        self.updated_at = Timestamp::now();

        Ok(())
    }
}

fn normalize_fields(
    code: impl Into<String>,
    name: impl Into<String>,
    account_type: impl Into<String>,
) -> Result<(String, String, String), ChartOfAccountError> {
    let code = code.into().trim().to_string();
    if code.is_empty() || code.chars().count() > MAX_CODE_LEN {
        return Err(ChartOfAccountError::InvalidCode);
    }
    let name = name.into().trim().to_string();
    if name.is_empty() || name.chars().count() > MAX_NAME_LEN {
        return Err(ChartOfAccountError::InvalidName);
    }
    let account_type = account_type.into().trim().to_uppercase();
    if !matches!(
        account_type.as_str(),
        "ASSET" | "LIABILITY" | "EQUITY" | "REVENUE" | "EXPENSE"
    ) {
        return Err(ChartOfAccountError::InvalidAccountType);
    }

    Ok((code, name, account_type))
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ChartOfAccountError {
    #[error("kode akun tidak valid")]
    InvalidCode,
    #[error("nama akun tidak valid")]
    InvalidName,
    #[error("tipe akun tidak valid")]
    InvalidAccountType,
}
