//! Middleware HTTP: autentikasi JWT dan pengecekan permission.
//!
//! Middleware auth memvalidasi token **dan** memastikan sesinya masih hidup
//! (`user_sessions` belum dicabut/kedaluwarsa), sehingga logout langsung
//! berlaku. Middleware permission butuh lookup `role_permissions`, jadi
//! hasilnya di-cache.

use axum::{
    extract::{FromRequestParts, Request, State},
    http::{HeaderMap, header, request::Parts},
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

use std::sync::Arc;

use sqlx::MySqlPool;

use crate::{
    config::Config, error::AppError, jwt, permission::PermissionChecker, session::SessionChecker,
    token::hash_token,
};

/// Identitas pemanggil yang disisipkan middleware auth ke request extension.
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub role: String,
    pub store_id: Option<Uuid>,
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

/// State middleware `auth`: konfigurasi JWT + pemeriksa sesi.
///
/// Dibungkus satu struct karena `from_fn_with_state` hanya menyuntikkan satu
/// nilai. `SessionChecker` dibuat sekali saat startup dan dibagikan lewat
/// `Arc`, jadi tidak ada pool baru per request.
#[derive(Clone)]
pub struct AuthGuard {
    config: Config,
    sessions: Arc<SessionChecker>,
}

impl AuthGuard {
    /// `pool` dipakai untuk memeriksa `user_sessions` pada setiap request.
    pub fn new(config: Config, pool: MySqlPool) -> Self {
        Self {
            config,
            sessions: Arc::new(SessionChecker::new(pool)),
        }
    }
}

/// Memvalidasi `Authorization: Bearer <token>` lalu menyimpan [`AuthUser`].
///
/// Dua lapis pemeriksaan: (1) tanda tangan dan `exp` pada JWT, (2) sesi di
/// `user_sessions` belum dicabut dan belum kedaluwarsa. Lapis kedua yang
/// membuat logout berlaku seketika; biayanya satu lookup unique index per
/// request.
pub async fn auth(
    State(guard): State<AuthGuard>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let token = bearer_token(req.headers())
        .ok_or_else(|| AppError::unauthorized("header Authorization tidak ada"))?;

    let claims = jwt::verify(token, &guard.config.jwt_secret)?;
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::unauthorized("sub pada token bukan UUID"))?;
    let store_id = claims
        .store_id
        .as_deref()
        .map(Uuid::parse_str)
        .transpose()
        .map_err(|_| AppError::unauthorized("store_id pada token bukan UUID"))?;

    if !guard.sessions.is_active(&hash_token(token)).await? {
        return Err(AppError::unauthorized(
            "sesi tidak valid atau sudah berakhir",
        ));
    }

    req.extensions_mut().insert(AuthUser {
        user_id,
        role: claims.role,
        store_id,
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
