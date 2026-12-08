//! Middleware HTTP: autentikasi JWT dan pengecekan permission.
//!
//! Middleware auth hanya memvalidasi token (tanpa database). Middleware
//! permission butuh lookup `role_permissions`, jadi hasilnya di-cache.

use axum::{
    extract::{FromRequestParts, Request, State},
    http::{header, request::Parts},
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

use crate::{
    config::Config,
    error::AppError,
    jwt,
    permission::{PermissionChecker, PermissionState},
};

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

/// Memvalidasi `Authorization: Bearer <token>` lalu menyimpan [`AuthUser`].
///
/// Hanya membaca header; tidak menyentuh database agar setiap request murah.
pub async fn auth(
    State(config): State<Config>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let token = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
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

/// Menolak request jika user tidak punya permission yang diminta.
///
/// Dipasang **setelah** middleware auth, karena membaca [`AuthUser`] dari
/// extension. Jika `AuthUser` tidak ada, hasilnya 401, bukan 403.
pub async fn permission(
    State(state): State<PermissionState>,
    req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let user = req
        .extensions()
        .get::<AuthUser>()
        .cloned()
        .ok_or_else(|| AppError::unauthorized("belum login"))?;

    if !state.checker.has(&user.role, state.permission()).await? {
        return Err(AppError::forbidden(format!(
            "butuh permission {}",
            state.permission()
        )));
    }

    Ok(next.run(req).await)
}

/// Membuat state untuk middleware [`permission`] pada satu route.
///
/// Dipisah menjadi fungsi agar pemanggil tidak perlu menyentuh detail
/// `PermissionChecker`.
pub fn require_permission(
    checker: std::sync::Arc<PermissionChecker>,
    permission: &'static str,
) -> PermissionState {
    PermissionState::new(checker, permission)
}
