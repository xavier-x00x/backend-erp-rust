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
/// permission tetap muncul. Permission yang sudah dihapus tidak ikut terbaca.
const ROLE_QUERY: &str = "SELECT r.id, r.name, r.description, r.created_at, r.updated_at, \
     p.code AS permission_code \
     FROM roles r \
     LEFT JOIN role_permissions rp ON rp.role_id = r.id \
     LEFT JOIN permissions p ON p.id = rp.permission_id AND p.deleted_at IS NULL";

/// Kolom tabel `permissions` yang dibaca repository ini.
const PERMISSION_COLUMNS: &str = "id, name, code, description, created_at, updated_at";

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
        let query = format!(
            "{ROLE_QUERY} WHERE r.deleted_at IS NULL ORDER BY r.name ASC, p.code ASC"
        );
        let rows = sqlx::query_as::<_, RoleRow>(sqlx::AssertSqlSafe(query))
            .fetch_all(&self.pool)
            .await?;

        roles_from_rows(rows)
    }

    async fn find_role_by_id(&self, id: Uuid) -> Result<Option<Role>, AppError> {
        let query = format!(
            "{ROLE_QUERY} WHERE r.id = ? AND r.deleted_at IS NULL ORDER BY p.code ASC"
        );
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

    async fn update_role(&self, role: &Role) -> Result<(), AppError> {
        let role_id = role.id.to_string();
        let mut tx = self.pool.begin().await?;

        // `FOR UPDATE` mengunci baris agar nama lama tidak berubah di tengah jalan.
        let lama: Option<String> = sqlx::query_scalar(
            "SELECT name FROM roles WHERE id = ? AND deleted_at IS NULL FOR UPDATE",
        )
        .bind(&role_id)
        .fetch_optional(&mut *tx)
        .await?;
        let Some(lama) = lama else {
            return Err(AppError::not_found("role tidak ditemukan"));
        };

        // User menyimpan nama role sebagai teks, bukan foreign key, jadi ganti
        // nama harus ditolak seperti delete bila role masih dipakai.
        if lama != role.name {
            let dipakai: i64 =
                sqlx::query_scalar("SELECT CAST(COUNT(*) AS SIGNED) FROM users WHERE role = ?")
                    .bind(&lama)
                    .fetch_one(&mut *tx)
                    .await?;
            if dipakai > 0 {
                return Err(AppError::conflict(
                    "role masih dipakai user; nama tidak bisa diganti",
                ));
            }
        }

        sqlx::query(
            "UPDATE roles SET name = ?, description = ?, updated_at = ? \
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(&role.name)
        .bind(&role.description)
        .bind(shared::time_conv::ts_to_sql(role.updated_at))
        .bind(&role_id)
        .execute(&mut *tx)
        .await
        .map_err(|err| map_unique(err, "nama role sudah dipakai"))?;

        tx.commit().await?;
        Ok(())
    }

    async fn delete_role(&self, id: Uuid) -> Result<(), AppError> {
        let role_id = id.to_string();
        let mut tx = self.pool.begin().await?;

        // `deleted_at` ikut dibaca agar hapus ulang tetap sukses: baris yang
        // sudah tidak aktif tidak perlu diubah lagi. `NotFound` hanya untuk ID
        // yang tidak pernah ada, jadi tidak ada 404 palsu.
        let baris: Option<(String, Option<time::PrimitiveDateTime>)> = sqlx::query_as(
            "SELECT name, deleted_at FROM roles WHERE id = ? FOR UPDATE",
        )
        .bind(&role_id)
        .fetch_optional(&mut *tx)
        .await?;
        let Some((nama, deleted_at)) = baris else {
            return Err(AppError::not_found("role tidak ditemukan"));
        };
        if deleted_at.is_some() {
            // Sudah terhapus: hapus ulang tetap sukses tanpa mengubah apa pun.
            return Ok(());
        }

        // User menyimpan nama role sebagai teks, bukan foreign key, jadi role
        // yang masih dipakai harus ditolak agar user tidak kehilangan akses.
        let dipakai: i64 =
            sqlx::query_scalar("SELECT CAST(COUNT(*) AS SIGNED) FROM users WHERE role = ?")
                .bind(&nama)
                .fetch_one(&mut *tx)
                .await?;
        if dipakai > 0 {
            return Err(AppError::conflict("role masih dipakai user"));
        }

        sqlx::query(
            "UPDATE roles SET deleted_at = ?, updated_at = ? WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(shared::time_conv::ts_to_sql(jiff::Timestamp::now()))
        .bind(shared::time_conv::ts_to_sql(jiff::Timestamp::now()))
        .bind(&role_id)
        .execute(&mut *tx)
        .await?;

        sqlx::query("DELETE FROM role_permissions WHERE role_id = ?")
            .bind(&role_id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(())
    }

    async fn set_role_permissions(&self, role_id: Uuid, codes: &[String]) -> Result<(), AppError> {
        let mut tx = self.pool.begin().await?;

        let ada: Option<String> =
            sqlx::query_scalar("SELECT id FROM roles WHERE id = ? AND deleted_at IS NULL")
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
        let query = format!(
            "SELECT {PERMISSION_COLUMNS} FROM permissions \
             WHERE deleted_at IS NULL ORDER BY code ASC"
        );
        let rows = sqlx::query_as::<_, PermissionRow>(sqlx::AssertSqlSafe(query))
            .fetch_all(&self.pool)
            .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn find_permission_by_id(&self, id: Uuid) -> Result<Option<Permission>, AppError> {
        let query = format!(
            "SELECT {PERMISSION_COLUMNS} FROM permissions WHERE id = ? AND deleted_at IS NULL"
        );
        let row = sqlx::query_as::<_, PermissionRow>(sqlx::AssertSqlSafe(query))
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn update_permission(&self, permission: &Permission) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE permissions SET name = ?, code = ?, description = ?, updated_at = ? \
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(&permission.name)
        .bind(&permission.code)
        .bind(&permission.description)
        .bind(shared::time_conv::ts_to_sql(permission.updated_at))
        .bind(permission.id.to_string())
        .execute(&self.pool)
        .await
        .map_err(|err| map_unique(err, "nama atau kode permission sudah dipakai"))?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("permission tidak ditemukan"));
        }

        Ok(())
    }

    async fn delete_permission(&self, id: Uuid) -> Result<(), AppError> {
        let permission_id = id.to_string();
        let now = shared::time_conv::ts_to_sql(jiff::Timestamp::now());
        let mut tx = self.pool.begin().await?;

        // `deleted_at` dibaca tanpa filter agar hapus ulang tetap sukses;
        // `NotFound` hanya untuk ID yang tidak pernah ada.
        let baris: Option<Option<time::PrimitiveDateTime>> =
            sqlx::query_scalar("SELECT deleted_at FROM permissions WHERE id = ?")
                .bind(&permission_id)
                .fetch_optional(&mut *tx)
                .await?;
        let Some(deleted_at) = baris else {
            return Err(AppError::not_found("permission tidak ditemukan"));
        };
        if deleted_at.is_some() {
            // Sudah terhapus: hapus ulang tetap sukses tanpa mengubah apa pun.
            return Ok(());
        }

        sqlx::query(
            "UPDATE permissions SET deleted_at = ?, updated_at = ? \
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(now)
        .bind(now)
        .bind(&permission_id)
        .execute(&mut *tx)
        .await?;

        sqlx::query("DELETE FROM role_permissions WHERE permission_id = ?")
            .bind(&permission_id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(())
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
