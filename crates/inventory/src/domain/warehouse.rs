use jiff::Timestamp;
use uuid::Uuid;

pub const MAX_NAME_LEN: usize = 255;
pub const MAX_CODE_LEN: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warehouse {
    pub id: Uuid,
    pub store_id: Option<Uuid>,
    pub code: String,
    pub name: String,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Warehouse {
    pub fn new(
        store_id: Uuid,
        code: impl Into<String>,
        name: impl Into<String>,
    ) -> Result<Self, WarehouseError> {
        let code = normalize(code.into(), MAX_CODE_LEN)?;
        let name = normalize(name.into(), MAX_NAME_LEN)?;
        let now = Timestamp::now();
        Ok(Self {
            id: Uuid::now_v7(),
            store_id: Some(store_id),
            code,
            name,
            is_active: true,
            created_at: now,
            updated_at: now,
        })
    }

    pub fn update(
        &mut self,
        store_id: Uuid,
        code: String,
        name: String,
        is_active: bool,
    ) -> Result<(), WarehouseError> {
        self.store_id = Some(store_id);
        self.code = normalize(code, MAX_CODE_LEN)?;
        self.name = normalize(name, MAX_NAME_LEN)?;
        self.is_active = is_active;
        self.updated_at = Timestamp::now();
        Ok(())
    }
}

fn normalize(value: String, max: usize) -> Result<String, WarehouseError> {
    let value = value.trim().to_string();
    if value.is_empty() {
        return Err(WarehouseError::Empty);
    }
    if value.chars().count() > max {
        return Err(WarehouseError::TooLong);
    }
    Ok(value)
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum WarehouseError {
    #[error("kode/nama wajib diisi")]
    Empty,
    #[error("melebihi panjang maksimum")]
    TooLong,
}
