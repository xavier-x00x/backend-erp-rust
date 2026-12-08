//! Implementasi [`RoleRepository`] dengan sqlx dan MySQL.

use shared::error::AppError;
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::{
    domain::role::{Permission, Role},
    infrastructure::{
        mapper::roles_from_rows,
        models::{PermissionRow, RoleRow},
        repositories::user_repository::map_unique,
    },
    ports::role_repository::RoleRepository,
};

/// Join yang dipakai daftar dan detail role. `LEFT JOIN` dipakai agar role tanpa
/// permission tetap muncul.
const ROLE_QUERY: &str = "SELECT r.id, r.name, r.description, r.created_at, r.updated_at, \
     p.code AS permission_code \
     FROM roles r \
     LEFT JOIN role_permissions rp ON rp.role_id = r.id \
     LEFT JOIN permissions p ON p.id = rp.permission_id";

/// Repository role dan permission berbasis pool MySQL bersama.
pub struct SqlxRoleRepository {
    pool: MySqlPool,
}

impl SqlxRoleRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl RoleRepository for SqlxRoleRepository {
    async fn list_roles(&self) -> Result<Vec<Role>, AppError> {
        let query = format!("{ROLE_QUERY} ORDER BY r.name ASC, p.code ASC");
        let rows = sqlx::query_as::<_, RoleRow>(sqlx::AssertSqlSafe(query))
            .fetch_all(&self.pool)
            .await?;

        roles_from_rows(rows)
    }

    async fn find_role_by_id(&self, id: Uuid) -> Result<Option<Role>, AppError> {
        let query = format!("{ROLE_QUERY} WHERE r.id = ? ORDER BY p.code ASC");
        let rows = sqlx::query_as::<_, RoleRow>(sqlx::AssertSqlSafe(query))
            .bind(id.to_string())
            .fetch_all(&self.pool)
            .await?;

        Ok(roles_from_rows(rows)?.into_iter().next())
    }

    async fn create_role(&self, role: &Role) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO roles (id, name, description, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(role.id.to_string())
        .bind(&role.name)
        .bind(&role.description)
        .bind(shared::time_conv::ts_to_sql(role.created_at))
        .bind(shared::time_conv::ts_to_sql(role.updated_at))
        .execute(&self.pool)
        .await
        .map_err(|err| map_unique(err, "nama role sudah dipakai"))?;

        Ok(())
    }

    async fn set_role_permissions(&self, role_id: Uuid, codes: &[String]) -> Result<(), AppError> {
        let mut tx = self.pool.begin().await?;

        let ada: Option<String> = sqlx::query_scalar("SELECT id FROM roles WHERE id = ?")
            .bind(role_id.to_string())
            .fetch_optional(&mut *tx)
            .await?;
        if ada.is_none() {
            return Err(AppError::not_found("role tidak ditemukan"));
        }

        sqlx::query("DELETE FROM role_permissions WHERE role_id = ?")
            .bind(role_id.to_string())
            .execute(&mut *tx)
            .await?;

        for code in codes {
            // `INSERT ... SELECT` sekaligus memastikan kode permission benar-benar
            // ada; rows_affected 0 berarti kodenya tidak dikenal.
            let result = sqlx::query(
                "INSERT INTO role_permissions (role_id, permission_id) \
                 SELECT ?, id FROM permissions WHERE code = ?",
            )
            .bind(role_id.to_string())
            .bind(code)
            .execute(&mut *tx)
            .await?;

            if result.rows_affected() == 0 {
                // Transaksi di-drop tanpa commit, sehingga perubahan dibatalkan.
                return Err(AppError::validation(format!(
                    "permission {code} tidak dikenal"
                )));
            }
        }

        tx.commit().await?;
        Ok(())
    }

    async fn list_permissions(&self) -> Result<Vec<Permission>, AppError> {
        let rows = sqlx::query_as::<_, PermissionRow>(
            "SELECT id, name, code, description, created_at, updated_at FROM permissions \
             ORDER BY code ASC",
        )
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn create_permission(&self, permission: &Permission) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO permissions (id, name, code, description, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(permission.id.to_string())
        .bind(&permission.name)
        .bind(&permission.code)
        .bind(&permission.description)
        .bind(shared::time_conv::ts_to_sql(permission.created_at))
        .bind(shared::time_conv::ts_to_sql(permission.updated_at))
        .execute(&self.pool)
        .await
        .map_err(|err| map_unique(err, "nama atau kode permission sudah dipakai"))?;

        Ok(())
    }
}
