//! Konversi model database ke entity domain.

use shared::{error::AppError, time_conv::sql_to_ts};
use uuid::Uuid;

use crate::{
    domain::{
        role::{Permission, Role},
        user::User,
    },
    infrastructure::models::{PermissionRow, RoleRow, SessionRow, UserRow},
    ports::session_repository::Session,
};

impl TryFrom<UserRow> for User {
    type Error = AppError;

    fn try_from(row: UserRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: parse_uuid(&row.id, "id user")?,
            email: row.email,
            password_hash: row.password_hash,
            full_name: row.full_name,
            is_active: row.is_active,
            role: row.role,
            store_id: row
                .store_id
                .map(|value| parse_uuid(&value, "store_id user"))
                .transpose()?,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

impl TryFrom<SessionRow> for Session {
    type Error = AppError;

    fn try_from(row: SessionRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: parse_uuid(&row.id, "id sesi")?,
            user_id: parse_uuid(&row.user_id, "user_id sesi")?,
            token_hash: row.token_hash,
            expires_at: sql_to_ts(row.expires_at)?,
            revoked_at: row.revoked_at.map(sql_to_ts).transpose()?,
            created_at: sql_to_ts(row.created_at)?,
        })
    }
}

impl TryFrom<PermissionRow> for Permission {
    type Error = AppError;

    fn try_from(row: PermissionRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: parse_uuid(&row.id, "id permission")?,
            name: row.name,
            code: row.code,
            description: row.description,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

/// Mengelompokkan baris join role + permission menjadi satu [`Role`] per role.
///
/// Query wajib `ORDER BY r.name, p.code` agar baris satu role berurutan; tanpa
/// itu satu role bisa terpecah menjadi beberapa entri.
pub fn roles_from_rows(rows: Vec<RoleRow>) -> Result<Vec<Role>, AppError> {
    let mut roles: Vec<Role> = Vec::new();

    for row in rows {
        let id = parse_uuid(&row.id, "id role")?;

        match roles.last_mut() {
            Some(role) if role.id == id => {
                if let Some(code) = row.permission_code {
                    role.permissions.push(code);
                }
            }
            _ => {
                let mut role = Role {
                    id,
                    name: row.name,
                    description: row.description,
                    permissions: Vec::new(),
                    created_at: sql_to_ts(row.created_at)?,
                    updated_at: sql_to_ts(row.updated_at)?,
                };
                if let Some(code) = row.permission_code {
                    role.permissions.push(code);
                }
                roles.push(role);
            }
        }
    }

    Ok(roles)
}

fn parse_uuid(raw: &str, field: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw)
        .map_err(|_| AppError::Internal(anyhow::anyhow!("{field} pada database tidak valid")))
}
