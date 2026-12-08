//! Middleware HTTP: autentikasi JWT dan pengecekan permission.
//!
//! Middleware auth hanya memvalidasi token (tanpa database). Middleware
//! permission butuh lookup `role_permissions`, jadi hasilnya di-cache.

use axum::{
    extract::{FromRequestParts, Request, State},
    http::{HeaderMap, header, request::Parts},
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

use std::sync::Arc;

use crate::{config::Config, error::AppError, jwt, permission::PermissionChecker};

/// Identitas pemanggil yang disisipkan middleware auth ke request extension.
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub role: String,
}

impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<AuthUser>()
            .cloned()
            .ok_or_else(|| AppError::unauthorized("belum login"))
    }
}

/// Mengambil token Bearer dari header `Authorization` tanpa memvalidasinya.
///
/// Dipakai middleware auth dan handler logout, karena logout butuh token asli
/// untuk mencari hash sesinya.
pub fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
}

/// Memvalidasi `Authorization: Bearer <token>` lalu menyimpan [`AuthUser`].
///
/// Hanya membaca header; tidak menyentuh database agar setiap request murah.
pub async fn auth(
    State(config): State<Config>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let token = bearer_token(req.headers())
        .ok_or_else(|| AppError::unauthorized("header Authorization tidak ada"))?;

    let claims = jwt::verify(token, &config.jwt_secret)?;
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::unauthorized("sub pada token bukan UUID"))?;

    req.extensions_mut().insert(AuthUser {
        user_id,
        role: claims.role,
    });

    Ok(next.run(req).await)
}

/// State middleware `permission`: pemeriksa permission + kode yang diminta.
///
/// `from_fn_with_state` menyuntikkan state ini ke request, sehingga middleware
/// tidak perlu (dan tidak bisa) membaca `AppState` milik router. Karena itu
/// `router()` modul identity menerima `&AppState`; lihat catatan `rules.md` 2.4.
#[derive(Clone)]
pub struct PermissionGuard {
    checker: Arc<PermissionChecker>,
    permission: &'static str,
}

impl PermissionGuard {
    /// Membuat guard untuk satu kode permission.
    pub fn new(checker: Arc<PermissionChecker>, permission: &'static str) -> Self {
        Self {
            checker,
            permission,
        }
    }
}

/// Menolak request jika user tidak punya permission yang diminta.
///
/// Dipasang **setelah** middleware auth, karena membaca [`AuthUser`] dari
/// extension. Jika `AuthUser` tidak ada, hasilnya 401, bukan 403.
pub async fn permission(
    State(guard): State<PermissionGuard>,
    req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let user = req
        .extensions()
        .get::<AuthUser>()
        .cloned()
        .ok_or_else(|| AppError::unauthorized("belum login"))?;

    if !guard.checker.has(&user.role, guard.permission).await? {
        return Err(AppError::forbidden(format!(
            "butuh permission {}",
            guard.permission
        )));
    }

    Ok(next.run(req).await)
}
