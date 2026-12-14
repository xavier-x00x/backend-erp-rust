//! Handler role dan permission.
//!
//! Semua endpoint di sini butuh `identity.role.manage`, termasuk membaca,
//! karena daftar role/permission hanya relevan untuk pengelola akses.

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    middleware as axum_middleware,
    routing::{get, put},
};
use shared::{
    error::AppError,
    middleware::{self, PermissionGuard},
    response::ApiResponse,
    state::AppState,
};
use uuid::Uuid;
use validator::Validate;

use crate::{
    cqrs::{
        commands::{
            create_permission::{CreatePermissionCommand, CreatePermissionHandler},
            create_role::{CreateRoleCommand, CreateRoleHandler},
            delete_permission::{DeletePermissionCommand, DeletePermissionHandler},
            delete_role::{DeleteRoleCommand, DeleteRoleHandler},
            set_role_permissions::{SetRolePermissionsCommand, SetRolePermissionsHandler},
            update_permission::{UpdatePermissionCommand, UpdatePermissionHandler},
            update_role::{UpdateRoleCommand, UpdateRoleHandler},
        },
        queries::{
            list_permissions::{ListPermissionsHandler, ListPermissionsQuery},
            list_roles::{ListRolesHandler, ListRolesQuery},
        },
    },
    infrastructure::repositories::role_repository::SqlxRoleRepository,
    ports::role_repository::RoleRepository,
    presentation::dto::{
        CreatePermissionRequest, CreateRoleRequest, PermissionResponse, RoleResponse,
        SetRolePermissionsRequest, UpdatePermissionRequest, UpdateRoleRequest,
    },
};

/// Kode permission untuk mengelola role dan pemetaan permission.
const PERMISSION_MANAGE: &str = "identity.role.manage";

/// Router role dan permission.
pub fn routes(state: &AppState) -> Router<AppState> {
    Router::new()
        .route("/api/v1/identity/roles", get(list_roles).post(create_role))
        .route(
            "/api/v1/identity/roles/{id}",
            put(update_role).delete(delete_role),
        )
        .route(
            "/api/v1/identity/roles/{id}/permissions",
            put(set_role_permissions),
        )
        .route(
            "/api/v1/identity/permissions",
            get(list_permissions).post(create_permission),
        )
        .route(
            "/api/v1/identity/permissions/{id}",
            put(update_permission).delete(delete_permission),
        )
        .route_layer(axum_middleware::from_fn_with_state(
            PermissionGuard::new(std::sync::Arc::clone(&state.permissions), PERMISSION_MANAGE),
            middleware::permission,
        ))
}

/// `GET /api/v1/identity/roles` → semua role + kode permission-nya.
async fn list_roles(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<RoleResponse>>>, AppError> {
    let repo = SqlxRoleRepository::new(state.pool.clone());

    let hasil = ListRolesHandler::new(&repo).handle(ListRolesQuery).await?;

    let data: Vec<RoleResponse> = hasil.items.iter().map(RoleResponse::from).collect();

    Ok(Json(ApiResponse::ok(data)))
}

/// `POST /api/v1/identity/roles` → `201` role baru tanpa permission.
async fn create_role(
    State(state): State<AppState>,
    Json(req): Json<CreateRoleRequest>,
) -> Result<(StatusCode, Json<ApiResponse<RoleResponse>>), AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let repo = SqlxRoleRepository::new(state.pool.clone());

    let id = CreateRoleHandler::new(&repo)
        .handle(CreateRoleCommand {
            name: req.name,
            description: req.description,
        })
        .await?;

    let role = repo
        .find_role_by_id(id)
        .await?
        .ok_or_else(|| AppError::not_found("role tidak ditemukan"))?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(RoleResponse::from(&role))),
    ))
}

/// `PUT /api/v1/identity/roles/{id}` → role dengan nama dan deskripsi baru.
async fn update_role(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateRoleRequest>,
) -> Result<Json<ApiResponse<RoleResponse>>, AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let id = parse_id(&id)?;
    let repo = SqlxRoleRepository::new(state.pool.clone());

    let mut uow = shared::uow::UnitOfWork::begin(&state.pool).await?;
    UpdateRoleHandler::new(&repo)
        .handle(
            &mut uow,
            UpdateRoleCommand {
                id,
                name: req.name,
                description: req.description,
            },
        )
        .await?;
    uow.commit().await?;

    let role = repo
        .find_role_by_id(id)
        .await?
        .ok_or_else(|| AppError::not_found("role tidak ditemukan"))?;

    Ok(Json(ApiResponse::ok(RoleResponse::from(&role))))
}

/// `DELETE /api/v1/identity/roles/{id}` → `204`, role dihapus lunak.
async fn delete_role(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = parse_id(&id)?;
    let repo = SqlxRoleRepository::new(state.pool.clone());

    let mut uow = shared::uow::UnitOfWork::begin(&state.pool).await?;
    DeleteRoleHandler::new(&repo)
        .handle(&mut uow, DeleteRoleCommand { id })
        .await?;
    uow.commit().await?;

    state.permissions.clear().await;

    Ok(StatusCode::NO_CONTENT)
}

/// `PUT /api/v1/identity/roles/{id}/permissions` → role dengan daftar baru.
///
/// Cache `PermissionChecker` dikosongkan setelah perubahan agar middleware
/// langsung memakai pemetaan terbaru, tanpa menunggu TTL 60 detik.
async fn set_role_permissions(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<SetRolePermissionsRequest>,
) -> Result<Json<ApiResponse<RoleResponse>>, AppError> {
    let id = parse_id(&id)?;
    let repo = SqlxRoleRepository::new(state.pool.clone());

    let mut uow = shared::uow::UnitOfWork::begin(&state.pool).await?;
    SetRolePermissionsHandler::new(&repo)
        .handle(
            &mut uow,
            SetRolePermissionsCommand {
                role_id: id,
                permission_codes: req.permission_codes,
            },
        )
        .await?;
    uow.commit().await?;

    state.permissions.clear().await;

    let role = repo
        .find_role_by_id(id)
        .await?
        .ok_or_else(|| AppError::not_found("role tidak ditemukan"))?;

    Ok(Json(ApiResponse::ok(RoleResponse::from(&role))))
}

/// `GET /api/v1/identity/permissions` → semua permission.
async fn list_permissions(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<PermissionResponse>>>, AppError> {
    let repo = SqlxRoleRepository::new(state.pool.clone());

    let hasil = ListPermissionsHandler::new(&repo)
        .handle(ListPermissionsQuery)
        .await?;

    let data: Vec<PermissionResponse> = hasil.items.iter().map(PermissionResponse::from).collect();

    Ok(Json(ApiResponse::ok(data)))
}

/// `POST /api/v1/identity/permissions` → `201` permission baru.
async fn create_permission(
    State(state): State<AppState>,
    Json(req): Json<CreatePermissionRequest>,
) -> Result<(StatusCode, Json<ApiResponse<PermissionResponse>>), AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let repo = SqlxRoleRepository::new(state.pool.clone());

    let id = CreatePermissionHandler::new(&repo)
        .handle(CreatePermissionCommand {
            name: req.name,
            code: req.code,
            description: req.description,
        })
        .await?;

    let permission = repo
        .list_permissions()
        .await?
        .into_iter()
        .find(|permission| permission.id == id)
        .ok_or_else(|| AppError::not_found("permission tidak ditemukan"))?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(PermissionResponse::from(&permission))),
    ))
}

/// `PUT /api/v1/identity/permissions/{id}` → permission terbaru.
async fn update_permission(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdatePermissionRequest>,
) -> Result<Json<ApiResponse<PermissionResponse>>, AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let id = parse_uuid(&id, "id permission")?;
    let repo = SqlxRoleRepository::new(state.pool.clone());

    UpdatePermissionHandler::new(&repo)
        .handle(UpdatePermissionCommand {
            id,
            name: req.name,
            code: req.code,
            description: req.description,
        })
        .await?;

    state.permissions.clear().await;

    let permission = repo
        .find_permission_by_id(id)
        .await?
        .ok_or_else(|| AppError::not_found("permission tidak ditemukan"))?;

    Ok(Json(ApiResponse::ok(PermissionResponse::from(&permission))))
}

/// `DELETE /api/v1/identity/permissions/{id}` → `204`, permission dihapus lunak.
async fn delete_permission(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = parse_uuid(&id, "id permission")?;
    let repo = SqlxRoleRepository::new(state.pool.clone());

    let mut uow = shared::uow::UnitOfWork::begin(&state.pool).await?;
    DeletePermissionHandler::new(&repo)
        .handle(&mut uow, DeletePermissionCommand { id })
        .await?;
    uow.commit().await?;

    state.permissions.clear().await;

    Ok(StatusCode::NO_CONTENT)
}

/// Mengubah path parameter role menjadi UUID dengan pesan berbahasa Indonesia.
fn parse_id(raw: &str) -> Result<Uuid, AppError> {
    parse_uuid(raw, "id role")
}

/// Mengubah path parameter menjadi UUID dengan nama field pada pesan error.
fn parse_uuid(raw: &str, field: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|_| AppError::validation(format!("{field} bukan UUID yang valid")))
}
