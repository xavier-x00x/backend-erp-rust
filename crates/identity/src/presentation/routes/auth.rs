//! Handler sesi: daftar, login, refresh, logout, profil sendiri, dan ganti
//! password sendiri.

use std::net::SocketAddr;

use axum::{
    Json,
    extract::{ConnectInfo, State},
    http::{HeaderMap, StatusCode},
};
use shared::{
    error::AppError,
    middleware::{self, AuthUser},
    response::ApiResponse,
    state::AppState,
};
use validator::Validate;

use crate::{
    cqrs::{
        commands::{
            change_own_password::{ChangeOwnPasswordCommand, ChangeOwnPasswordHandler},
            login::{LoginCommand, LoginHandler},
            logout::{LogoutCommand, LogoutHandler},
            refresh::{RefreshCommand, RefreshHandler},
            register::{RegisterCommand, RegisterHandler},
        },
        queries::get_user::{GetUserHandler, GetUserQuery},
    },
    infrastructure::repositories::{
        session_repository::SqlxSessionRepository, user_repository::SqlxUserRepository,
    },
    presentation::dto::{
        ChangeOwnPasswordRequest, LoginRequest, LoginResponse, RefreshRequest, RefreshResponse,
        RegisterRequest, UserResponse,
    },
};

/// `POST /api/v1/identity/register` → `201` token + data user.
///
/// Publik, seperti login. Email duplikat dijawab `409`.
pub async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<ApiResponse<LoginResponse>>), AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let users = SqlxUserRepository::new(state.pool.clone());
    let sessions = SqlxSessionRepository::new(state.pool.clone());

    let hasil = RegisterHandler::new(&users, &sessions)
        .handle(
            RegisterCommand {
                email: req.email,
                password: req.password,
                full_name: req.full_name,
                store_id: req.store_id,
            },
            &state.config.jwt_secret,
            state.config.jwt_expiry_seconds,
        )
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(LoginResponse {
            token: hasil.token,
            token_type: "Bearer",
            expires_in: hasil.expires_in,
            user: UserResponse::from(&hasil.user),
        })),
    ))
}

/// `POST /api/v1/identity/refresh` → token baru.
///
/// Route ini publik karena token yang ditukar boleh saja sudah lewat `exp`.
/// Yang menentukan sesi masih hidup adalah baris `user_sessions`.
pub async fn refresh(
    State(state): State<AppState>,
    Json(req): Json<RefreshRequest>,
) -> Result<Json<ApiResponse<RefreshResponse>>, AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let sessions = SqlxSessionRepository::new(state.pool.clone());
    let users = SqlxUserRepository::new(state.pool.clone());

    let hasil = RefreshHandler::new(&users, &sessions)
        .handle(
            RefreshCommand { token: req.token },
            &state.config.jwt_secret,
            state.config.jwt_expiry_seconds,
        )
        .await?;

    Ok(Json(ApiResponse::ok(RefreshResponse {
        token: hasil.token,
        token_type: "Bearer",
        expires_in: hasil.expires_in,
    })))
}

/// `POST /api/v1/identity/login` → token + data user.
///
/// Dibatasi 5 percobaan per menit per email+IP. `main.rs` menjalankan server
/// dengan `into_make_service_with_connect_info`, jadi IP asli tersedia.
pub async fn login(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<ApiResponse<LoginResponse>>, AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let key = format!("login:{}:{}", req.email.trim().to_lowercase(), addr.ip());
    state.login_limiter.check(&key)?;

    let users = SqlxUserRepository::new(state.pool.clone());
    let sessions = SqlxSessionRepository::new(state.pool.clone());

    let hasil = LoginHandler::new(&users, &sessions)
        .handle(
            LoginCommand {
                email: req.email,
                password: req.password,
            },
            &state.config.jwt_secret,
            state.config.jwt_expiry_seconds,
        )
        .await?;

    // Login berhasil mengosongkan hitungan agar pengguna sah tidak terkena
    // batas karena percobaan sebelumnya.
    state.login_limiter.reset(&key);

    Ok(Json(ApiResponse::ok(LoginResponse {
        token: hasil.token,
        token_type: "Bearer",
        expires_in: hasil.expires_in,
        user: UserResponse::from(&hasil.user),
    })))
}

/// `POST /api/v1/identity/logout` → `204`, sesi ditandai `revoked_at`.
pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<StatusCode, AppError> {
    let token = middleware::bearer_token(&headers)
        .ok_or_else(|| AppError::unauthorized("header Authorization tidak ada"))?
        .to_string();

    let sessions = SqlxSessionRepository::new(state.pool.clone());
    LogoutHandler::new(&sessions)
        .handle(LogoutCommand { token })
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/v1/identity/me` → user pemilik token.
///
/// Mengambil ulang dari database supaya role terbaru ikut terlihat, bukan hanya
/// isi token yang bisa saja sudah tidak mutakhir.
pub async fn me(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<ApiResponse<UserResponse>>, AppError> {
    let repo = SqlxUserRepository::new(state.pool.clone());
    let user = GetUserHandler::new(&repo)
        .handle(GetUserQuery { id: user.user_id })
        .await?;

    Ok(Json(ApiResponse::ok(UserResponse::from(&user))))
}

/// `PUT /api/v1/identity/me/password` → `204`.
pub async fn change_own_password(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<ChangeOwnPasswordRequest>,
) -> Result<StatusCode, AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let repo = SqlxUserRepository::new(state.pool.clone());
    ChangeOwnPasswordHandler::new(&repo)
        .handle(ChangeOwnPasswordCommand {
            user_id: user.user_id,
            old_password: req.old_password,
            new_password: req.new_password,
        })
        .await?;

    Ok(StatusCode::NO_CONTENT)
}
