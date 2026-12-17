//! Handler resource `users` beserta lapisan permission-nya.
//!
//! Membaca daftar/detail butuh `identity.user.read`; menulis butuh
//! `identity.user.manage`. Role `admin` selalu lolos lewat `PermissionChecker`.

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    middleware as axum_middleware,
    routing::{get, patch, post, put},
};
use shared::{
    error::AppError,
    middleware::{self, PermissionGuard},
    response::{ApiResponse, Meta},
    state::AppState,
};
use uuid::Uuid;
use validator::Validate;

use crate::{
    cqrs::{
        commands::{
            create_user::{CreateUserCommand, CreateUserHandler},
            deactivate_user::{DeactivateUserCommand, DeactivateUserHandler},
            reset_password::{ResetPasswordCommand, ResetPasswordHandler},
            set_pin::{SetPinCommand, SetPinHandler},
            update_user::{UpdateUserCommand, UpdateUserHandler},
        },
        queries::{
            get_user::{GetUserHandler, GetUserQuery},
            list_users::{self, ListUsersHandler, ListUsersQuery},
        },
    },
    infrastructure::repositories::{
        pin_repository::SqlxPinRepository, user_repository::SqlxUserRepository,
    },
    presentation::dto::{
        CreateUserRequest, ListUsersParams, ResetPasswordRequest, SetPinRequest, UpdateUserRequest,
        UserResponse,
    },
};

/// Kode permission untuk membaca data user.
const PERMISSION_READ: &str = "identity.user.read";

/// Kode permission untuk mengubah data user.
const PERMISSION_MANAGE: &str = "identity.user.manage";

/// Router resource user.
pub fn routes(state: &AppState) -> Router<AppState> {
    let read = Router::new()
        .route("/api/v1/identity/users", get(list_users))
        .route("/api/v1/identity/users/{id}", get(get_user))
        .route_layer(axum_middleware::from_fn_with_state(
            PermissionGuard::new(std::sync::Arc::clone(&state.permissions), PERMISSION_READ),
            middleware::permission,
        ));

    let manage = Router::new()
        .route("/api/v1/identity/users", post(create_user))
        .route(
            "/api/v1/identity/users/{id}",
            patch(update_user).delete(deactivate_user),
        )
        .route("/api/v1/identity/users/{id}/password", put(reset_password))
        .route("/api/v1/identity/users/{id}/pin", put(set_pin))
        .route_layer(axum_middleware::from_fn_with_state(
            PermissionGuard::new(std::sync::Arc::clone(&state.permissions), PERMISSION_MANAGE),
            middleware::permission,
        ));

    read.merge(manage)
}

/// `GET /api/v1/identity/users?page=1&limit=20&is_active=true&role=kasir`.
async fn list_users(
    State(state): State<AppState>,
    Query(params): Query<ListUsersParams>,
) -> Result<Json<ApiResponse<Vec<UserResponse>>>, AppError> {
    let repo = SqlxUserRepository::new(state.pool.clone());

    let hasil = ListUsersHandler::new(&repo)
        .handle(ListUsersQuery {
            page: params.page.unwrap_or(1),
            limit: params.limit.unwrap_or(list_users::DEFAULT_LIMIT),
            is_active: params.is_active,
            role: params.role,
        })
        .await?;

    let data: Vec<UserResponse> = hasil.items.iter().map(UserResponse::from).collect();

    Ok(Json(ApiResponse::with_meta(
        data,
        Meta::new(hasil.page, hasil.limit, hasil.total),
    )))
}

/// `POST /api/v1/identity/users` → `201` berisi user baru.
async fn create_user(
    State(state): State<AppState>,
    Json(req): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<ApiResponse<UserResponse>>), AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let repo = SqlxUserRepository::new(state.pool.clone());

    let id = CreateUserHandler::new(&repo)
        .handle(CreateUserCommand {
            email: req.email,
            password: req.password,
            full_name: req.full_name,
            role: req.role,
            store_id: req.store_id,
        })
        .await?;

    let user = GetUserHandler::new(&repo)
        .handle(GetUserQuery { id })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(UserResponse::from(&user))),
    ))
}

/// `GET /api/v1/identity/users/{id}` → `404` bila tidak ada.
async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<UserResponse>>, AppError> {
    let id = parse_id(&id)?;
    let repo = SqlxUserRepository::new(state.pool.clone());

    let user = GetUserHandler::new(&repo)
        .handle(GetUserQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(UserResponse::from(&user))))
}

/// `PATCH /api/v1/identity/users/{id}` → profil terbaru.
async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateUserRequest>,
) -> Result<Json<ApiResponse<UserResponse>>, AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let id = parse_id(&id)?;
    let repo = SqlxUserRepository::new(state.pool.clone());

    UpdateUserHandler::new(&repo)
        .handle(UpdateUserCommand {
            id,
            full_name: req.full_name,
            role: req.role,
            store_id: req.store_id,
            is_active: req.is_active,
        })
        .await?;

    let user = GetUserHandler::new(&repo)
        .handle(GetUserQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(UserResponse::from(&user))))
}

/// `PUT /api/v1/identity/users/{id}/password` → `204`.
async fn reset_password(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<ResetPasswordRequest>,
) -> Result<StatusCode, AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let id = parse_id(&id)?;
    let repo = SqlxUserRepository::new(state.pool.clone());

    ResetPasswordHandler::new(&repo)
        .handle(ResetPasswordCommand {
            id,
            password: req.password,
        })
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

/// `PUT /api/v1/identity/users/{id}/pin` → `204`, PIN persetujuan diganti.
async fn set_pin(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<SetPinRequest>,
) -> Result<StatusCode, AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;
    if !req.pin.chars().all(|c| c.is_ascii_digit()) {
        return Err(AppError::validation("PIN harus 6 angka"));
    }

    let id = parse_id(&id)?;
    let repo = SqlxPinRepository::new(state.pool.clone());

    SetPinHandler::new(&repo)
        .handle(SetPinCommand {
            user_id: id,
            pin: req.pin,
        })
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /api/v1/identity/users/{id}` → `204`, user dinonaktifkan.
async fn deactivate_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = parse_id(&id)?;
    let repo = SqlxUserRepository::new(state.pool.clone());

    DeactivateUserHandler::new(&repo)
        .handle(DeactivateUserCommand { id })
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

/// Mengubah path parameter menjadi UUID dengan pesan berbahasa Indonesia.
fn parse_id(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|_| AppError::validation("id user bukan UUID yang valid"))
}
