use jiff::Timestamp;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountMapping {
    pub id: Uuid,
    pub from_account_id: Uuid,
    pub to_account_id: Uuid,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: Timestamp,
}

impl AccountMapping {
    pub fn new(from_account_id: Uuid, to_account_id: Uuid, description: Option<String>) -> Self {
        let description = description
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());

        Self {
            id: Uuid::now_v7(),
            from_account_id,
            to_account_id,
            description,
            is_active: true,
            created_at: Timestamp::now(),
        }
    }
}
