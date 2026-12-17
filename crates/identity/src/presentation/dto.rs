//! DTO HTTP identity. Terpisah dari entity domain (`rules.md` 11.4).
//!
//! Tidak ada DTO response yang memuat `password_hash` (aturan 20.4).

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::domain::{
    role::{Permission, Role},
    user::User,
};

/// Body `POST /api/v1/identity/users`.
#[derive(Debug, Deserialize, Validate)]
pub struct CreateUserRequest {
    #[validate(length(
        min = 1,
        max = 255,
        message = "email wajib diisi, maksimal 255 karakter"
    ))]
    pub email: String,
    #[validate(length(
        min = 8,
        max = 72,
        message = "password minimal 8 karakter, maksimal 72 byte"
    ))]
    pub password: String,
    #[validate(length(max = 255, message = "nama maksimal 255 karakter"))]
    pub full_name: Option<String>,
    #[validate(length(max = 50, message = "role maksimal 50 karakter"))]
    pub role: Option<String>,
    pub store_id: Option<Uuid>,
    pub is_active: Option<bool>,
}

/// Body `PATCH /api/v1/identity/users/{id}`. `None` berarti tidak diubah.
#[derive(Debug, Deserialize, Validate)]
pub struct UpdateUserRequest {
    #[validate(length(max = 255, message = "nama maksimal 255 karakter"))]
    pub full_name: Option<String>,
    #[validate(length(max = 50, message = "role maksimal 50 karakter"))]
    pub role: Option<String>,
    pub store_id: Option<Uuid>,
    pub is_active: Option<bool>,
}

/// Query string `GET /api/v1/identity/users`.
#[derive(Debug, Deserialize)]
pub struct ListUsersParams {
    pub page: Option<u32>,
    pub limit: Option<u32>,
    pub is_active: Option<bool>,
    pub role: Option<String>,
}

/// Body `PUT /api/v1/identity/users/{id}/password` (admin).
#[derive(Debug, Deserialize, Validate)]
pub struct ResetPasswordRequest {
    #[validate(length(
        min = 8,
        max = 72,
        message = "password minimal 8 karakter, maksimal 72 byte"
    ))]
    pub password: String,
}

/// Body `PUT /api/v1/identity/users/{id}/pin` (admin).
#[derive(Debug, Deserialize, Validate)]
pub struct SetPinRequest {
    #[validate(length(equal = 6, message = "PIN harus 6 angka"))]
    pub pin: String,
}

/// Body `PUT /api/v1/identity/me/password`.
#[derive(Debug, Deserialize, Validate)]
pub struct ChangeOwnPasswordRequest {
    #[validate(length(min = 1, message = "password lama wajib diisi"))]
    pub old_password: String,
    #[validate(length(
        min = 8,
        max = 72,
        message = "password baru minimal 8 karakter, maksimal 72 byte"
    ))]
    pub new_password: String,
}

/// Body `POST /api/v1/identity/login`.
#[derive(Debug, Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(length(min = 1, max = 255, message = "email wajib diisi"))]
    pub email: String,
    #[validate(length(min = 1, max = 72, message = "password wajib diisi, maksimal 72 byte"))]
    pub password: String,
}

/// Body `POST /api/v1/identity/register` (publik).
///
/// `role` sengaja tidak ada: pendaftaran mandiri selalu mendapat role default.
#[derive(Debug, Deserialize, Validate)]
pub struct RegisterRequest {
    #[validate(length(
        min = 1,
        max = 255,
        message = "email wajib diisi, maksimal 255 karakter"
    ))]
    pub email: String,
    #[validate(length(
        min = 8,
        max = 72,
        message = "password minimal 8 karakter, maksimal 72 byte"
    ))]
    pub password: String,
    #[validate(length(max = 255, message = "nama maksimal 255 karakter"))]
    pub full_name: Option<String>,
    pub store_id: Option<Uuid>,
    pub is_active: Option<bool>,
}

/// Bentuk user di response. Waktu dikirim sebagai string RFC 3339 (UTC).
#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id: Uuid,
    pub email: String,
    pub full_name: Option<String>,
    pub is_active: bool,
    pub role: String,
    pub store_id: Option<Uuid>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&User> for UserResponse {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            email: user.email.clone(),
            full_name: user.full_name.clone(),
            is_active: user.is_active,
            role: user.role.clone(),
            store_id: user.store_id,
            created_at: user.created_at.to_string(),
            updated_at: user.updated_at.to_string(),
        }
    }
}

/// Response login. `token` hanya muncul sekali di sini; yang disimpan di
/// database hanya hash-nya.
#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub token_type: &'static str,
    pub expires_in: i64,
    pub user: UserResponse,
}

/// Body `POST /api/v1/identity/refresh`.
#[derive(Debug, Deserialize, Validate)]
pub struct RefreshRequest {
    #[validate(length(min = 1, message = "token wajib diisi"))]
    pub token: String,
}

/// Response `POST /api/v1/identity/refresh`.
#[derive(Debug, Serialize)]
pub struct RefreshResponse {
    pub token: String,
    pub token_type: &'static str,
    pub expires_in: i64,
}

/// Body `POST /api/v1/identity/roles`.
#[derive(Debug, Deserialize, Validate)]
pub struct CreateRoleRequest {
    #[validate(length(
        min = 1,
        max = 50,
        message = "nama role wajib diisi, maksimal 50 karakter"
    ))]
    pub name: String,
    #[validate(length(max = 5000, message = "deskripsi maksimal 5000 karakter"))]
    pub description: Option<String>,
}

/// Body `PUT /api/v1/identity/roles/{id}`. Nama wajib; deskripsi diganti utuh.
#[derive(Debug, Deserialize, Validate)]
pub struct UpdateRoleRequest {
    #[validate(length(
        min = 1,
        max = 50,
        message = "nama role wajib diisi, maksimal 50 karakter"
    ))]
    pub name: String,
    #[validate(length(max = 5000, message = "deskripsi maksimal 5000 karakter"))]
    pub description: Option<String>,
}

/// Body `PUT /api/v1/identity/roles/{id}/permissions`.
#[derive(Debug, Default, Deserialize)]
pub struct SetRolePermissionsRequest {
    /// Daftar kode pengganti; kosong berarti role tanpa permission.
    #[serde(default)]
    pub permission_codes: Vec<String>,
}

/// Role beserta kode permission di response.
#[derive(Debug, Serialize)]
pub struct RoleResponse {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub permissions: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&Role> for RoleResponse {
    fn from(role: &Role) -> Self {
        Self {
            id: role.id,
            name: role.name.clone(),
            description: role.description.clone(),
            permissions: role.permissions.clone(),
            created_at: role.created_at.to_string(),
            updated_at: role.updated_at.to_string(),
        }
    }
}

/// Body `POST /api/v1/identity/permissions`.
#[derive(Debug, Deserialize, Validate)]
pub struct CreatePermissionRequest {
    #[validate(length(
        min = 1,
        max = 100,
        message = "nama permission wajib diisi, maksimal 100 karakter"
    ))]
    pub name: String,
    #[validate(length(
        min = 1,
        max = 100,
        message = "kode permission wajib diisi, maksimal 100 karakter"
    ))]
    pub code: String,
    #[validate(length(max = 5000, message = "deskripsi maksimal 5000 karakter"))]
    pub description: Option<String>,
}

/// Body `PUT /api/v1/identity/permissions/{id}`.
#[derive(Debug, Deserialize, Validate)]
pub struct UpdatePermissionRequest {
    #[validate(length(
        min = 1,
        max = 100,
        message = "nama permission wajib diisi, maksimal 100 karakter"
    ))]
    pub name: String,
    #[validate(length(
        min = 1,
        max = 100,
        message = "kode permission wajib diisi, maksimal 100 karakter"
    ))]
    pub code: String,
    #[validate(length(max = 5000, message = "deskripsi maksimal 5000 karakter"))]
    pub description: Option<String>,
}

/// Permission di response.
#[derive(Debug, Serialize)]
pub struct PermissionResponse {
    pub id: Uuid,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&Permission> for PermissionResponse {
    fn from(permission: &Permission) -> Self {
        Self {
            id: permission.id,
            name: permission.name.clone(),
            code: permission.code.clone(),
            description: permission.description.clone(),
            created_at: permission.created_at.to_string(),
            updated_at: permission.updated_at.to_string(),
        }
    }
}
