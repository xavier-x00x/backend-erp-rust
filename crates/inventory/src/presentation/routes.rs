use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
};
use serde::Deserialize;
use shared::{error::AppError, response::ApiResponse, state::AppState};
use uuid::Uuid;
use validator::Validate;

use crate::{
    cqrs::{
        commands::{
            create_store::{CreateStoreCommand, CreateStoreHandler},
            create_warehouse::{CreateWarehouseCommand, CreateWarehouseHandler},
            delete_store::{DeleteStoreCommand, DeleteStoreHandler},
            delete_warehouse::{DeleteWarehouseCommand, DeleteWarehouseHandler},
            update_store::{UpdateStoreCommand, UpdateStoreHandler},
            update_warehouse::{UpdateWarehouseCommand, UpdateWarehouseHandler},
        },
        queries::{
            get_store::{GetStoreHandler, GetStoreQuery},
            get_warehouse::{GetWarehouseHandler, GetWarehouseQuery},
            list_stores::{
                DEFAULT_LIMIT as STORE_DEFAULT_LIMIT, ListStoresHandler, ListStoresQuery,
            },
            list_warehouses::{
                DEFAULT_LIMIT as WH_DEFAULT_LIMIT, ListWarehousesHandler, ListWarehousesQuery,
            },
        },
    },
    infrastructure::repositories::{SqlxStoreRepository, SqlxWarehouseRepository},
    presentation::dto::{
        CreateStoreRequest, CreateWarehouseRequest, StoreResponse, UpdateStoreRequest,
        UpdateWarehouseRequest, WarehouseResponse,
    },
};

#[derive(Deserialize)]
pub struct ListStoresParams {
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}
#[derive(Deserialize)]
pub struct ListWarehousesParams {
    pub limit: Option<u32>,
    pub offset: Option<u32>,
    pub store_id: Option<Uuid>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/inventory/stores",
            get(list_stores).post(create_store),
        )
        .route(
            "/api/v1/inventory/stores/{id}",
            get(get_store).put(update_store).delete(delete_store),
        )
        .route(
            "/api/v1/inventory/warehouses",
            get(list_warehouses).post(create_warehouse),
        )
        .route(
            "/api/v1/inventory/warehouses/{id}",
            get(get_warehouse)
                .put(update_warehouse)
                .delete(delete_warehouse),
        )
}

async fn create_store(
    State(state): State<AppState>,
    Json(req): Json<CreateStoreRequest>,
) -> Result<(StatusCode, Json<ApiResponse<StoreResponse>>), AppError> {
    req.validate()
        .map_err(|e| AppError::validation(e.to_string()))?;
    let repo = SqlxStoreRepository::new(state.pool.clone());
    let store = CreateStoreHandler::new(&repo)
        .handle(CreateStoreCommand {
            code: req.code,
            name: req.name,
            address: req.address,
        })
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(StoreResponse::from(&store))),
    ))
}

async fn get_store(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<StoreResponse>>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id store tidak valid"))?;
    let repo = SqlxStoreRepository::new(state.pool.clone());
    let store = GetStoreHandler::new(&repo)
        .handle(GetStoreQuery { id })
        .await?;
    Ok(Json(ApiResponse::ok(StoreResponse::from(&store))))
}

async fn list_stores(
    State(state): State<AppState>,
    Query(params): Query<ListStoresParams>,
) -> Result<Json<ApiResponse<Vec<StoreResponse>>>, AppError> {
    let repo = SqlxStoreRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(STORE_DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);
    let stores = ListStoresHandler::new(&repo)
        .handle(ListStoresQuery { limit, offset })
        .await?;
    let data: Vec<StoreResponse> = stores.iter().map(StoreResponse::from).collect();
    Ok(Json(ApiResponse::ok(data)))
}

async fn update_store(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateStoreRequest>,
) -> Result<Json<ApiResponse<StoreResponse>>, AppError> {
    req.validate()
        .map_err(|e| AppError::validation(e.to_string()))?;
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id store tidak valid"))?;
    let repo = SqlxStoreRepository::new(state.pool.clone());
    let store = UpdateStoreHandler::new(&repo)
        .handle(UpdateStoreCommand {
            id,
            code: req.code,
            name: req.name,
            address: req.address,
            is_active: req.is_active,
        })
        .await?;
    Ok(Json(ApiResponse::ok(StoreResponse::from(&store))))
}

async fn delete_store(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id store tidak valid"))?;
    let repo = SqlxStoreRepository::new(state.pool.clone());
    DeleteStoreHandler::new(&repo)
        .handle(DeleteStoreCommand { id })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn create_warehouse(
    State(state): State<AppState>,
    Json(req): Json<CreateWarehouseRequest>,
) -> Result<(StatusCode, Json<ApiResponse<WarehouseResponse>>), AppError> {
    req.validate()
        .map_err(|e| AppError::validation(e.to_string()))?;
    let repo = SqlxWarehouseRepository::new(state.pool.clone());
    let warehouse = CreateWarehouseHandler::new(&repo)
        .handle(CreateWarehouseCommand {
            store_id: req.store_id,
            code: req.code,
            name: req.name,
        })
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(WarehouseResponse::from(&warehouse))),
    ))
}

async fn get_warehouse(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<WarehouseResponse>>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id gudang tidak valid"))?;
    let repo = SqlxWarehouseRepository::new(state.pool.clone());
    let warehouse = GetWarehouseHandler::new(&repo)
        .handle(GetWarehouseQuery { id })
        .await?;
    Ok(Json(ApiResponse::ok(WarehouseResponse::from(&warehouse))))
}

async fn list_warehouses(
    State(state): State<AppState>,
    Query(params): Query<ListWarehousesParams>,
) -> Result<Json<ApiResponse<Vec<WarehouseResponse>>>, AppError> {
    let repo = SqlxWarehouseRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(WH_DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);
    let warehouses = ListWarehousesHandler::new(&repo)
        .handle(ListWarehousesQuery {
            limit,
            offset,
            store_id: params.store_id,
        })
        .await?;
    let data: Vec<WarehouseResponse> = warehouses.iter().map(WarehouseResponse::from).collect();
    Ok(Json(ApiResponse::ok(data)))
}

async fn update_warehouse(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateWarehouseRequest>,
) -> Result<Json<ApiResponse<WarehouseResponse>>, AppError> {
    req.validate()
        .map_err(|e| AppError::validation(e.to_string()))?;
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id gudang tidak valid"))?;
    let repo = SqlxWarehouseRepository::new(state.pool.clone());
    let warehouse = UpdateWarehouseHandler::new(&repo)
        .handle(UpdateWarehouseCommand {
            id,
            store_id: req.store_id,
            code: req.code,
            name: req.name,
            is_active: req.is_active,
        })
        .await?;
    Ok(Json(ApiResponse::ok(WarehouseResponse::from(&warehouse))))
}

async fn delete_warehouse(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id gudang tidak valid"))?;
    let repo = SqlxWarehouseRepository::new(state.pool.clone());
    DeleteWarehouseHandler::new(&repo)
        .handle(DeleteWarehouseCommand { id })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
