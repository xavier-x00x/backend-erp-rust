use jiff::Timestamp;
use uuid::Uuid;

pub const MAX_NAME_LEN: usize = 255;
pub const MAX_CODE_LEN: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkCenter {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl WorkCenter {
    pub fn new(
        code: impl Into<String>,
        name: impl Into<String>,
        description: Option<String>,
    ) -> Result<Self, WorkCenterError> {
        let code = normalize(code.into(), MAX_CODE_LEN)?;
        let name = normalize(name.into(), MAX_NAME_LEN)?;
        let description = description
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());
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

    pub fn update(
        &mut self,
        code: String,
        name: String,
        description: Option<String>,
        is_active: bool,
    ) -> Result<(), WorkCenterError> {
        self.code = normalize(code, MAX_CODE_LEN)?;
        self.name = normalize(name, MAX_NAME_LEN)?;
        self.description = description
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());
        self.is_active = is_active;
        self.updated_at = Timestamp::now();
        Ok(())
    }
}

fn normalize(value: String, max: usize) -> Result<String, WorkCenterError> {
    let value = value.trim().to_string();
    if value.is_empty() {
        return Err(WorkCenterError::Empty);
    }
    if value.chars().count() > max {
        return Err(WorkCenterError::TooLong);
    }
    Ok(value)
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum WorkCenterError {
    #[error("kode/nama wajib diisi")]
    Empty,
    #[error("melebihi panjang maksimum")]
    TooLong,
}
