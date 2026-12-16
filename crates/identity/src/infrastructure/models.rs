//! Struct `FromRow` yang memetakan tabel MySQL apa adanya.
//!
//! UUID tetap `String` (`CHAR(36)`) dan waktu tetap `time::PrimitiveDateTime`;
//! konversinya ada di `mapper.rs`.

use time::PrimitiveDateTime;

/// Satu baris tabel `users`. `password_hash` hanya dipakai di lapisan ini dan
/// di domain, tidak pernah masuk DTO response.
#[derive(Debug, sqlx::FromRow)]
pub struct UserRow {
    pub id: String,
    pub email: String,
    pub password_hash: String,
    pub full_name: Option<String>,
    pub is_active: bool,
    pub role: String,
    pub store_id: Option<String>,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

/// Kolom PIN tabel `users` beserta hitungan percobaan salahnya.
#[derive(Debug, sqlx::FromRow)]
pub struct PinRow {
    pub pin_hash: Option<String>,
    pub pin_failed_attempts: i32,
    pub pin_locked_until: Option<PrimitiveDateTime>,
}

/// Satu baris tabel `user_sessions`.
#[derive(Debug, sqlx::FromRow)]
pub struct SessionRow {
    pub id: String,
    pub user_id: String,
    pub token_hash: String,
    pub expires_at: PrimitiveDateTime,
    pub revoked_at: Option<PrimitiveDateTime>,
    pub created_at: PrimitiveDateTime,
}

/// Satu baris hasil join `roles` + `role_permissions` + `permissions`.
///
/// Satu role bisa menghasilkan beberapa baris (satu per permission), yang
/// dikelompokkan kembali di `mapper::roles_from_rows`.
#[derive(Debug, sqlx::FromRow)]
pub struct RoleRow {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
    pub permission_code: Option<String>,
}

/// Satu baris tabel `permissions`.
#[derive(Debug, sqlx::FromRow)]
pub struct PermissionRow {
    pub id: String,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}
