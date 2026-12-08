use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
};
use serde::Deserialize;
use shared::{error::AppError, response::ApiResponse, state::AppState};
use uuid::Uuid;

use crate::{
    cqrs::{
        commands::{
            create_stock_adjustment::{CreateStockAdjustmentCommand, CreateStockAdjustmentHandler},
            create_stock_disposal::{CreateStockDisposalCommand, CreateStockDisposalHandler},
            create_store::{CreateStoreCommand, CreateStoreHandler},
            create_warehouse::{CreateWarehouseCommand, CreateWarehouseHandler},
            create_work_center::{CreateWorkCenterCommand, CreateWorkCenterHandler},
            delete_store::{DeleteStoreCommand, DeleteStoreHandler},
            delete_warehouse::{DeleteWarehouseCommand, DeleteWarehouseHandler},
            delete_work_center::{DeleteWorkCenterCommand, DeleteWorkCenterHandler},
            update_store::{UpdateStoreCommand, UpdateStoreHandler},
            update_warehouse::{UpdateWarehouseCommand, UpdateWarehouseHandler},
            update_work_center::{UpdateWorkCenterCommand, UpdateWorkCenterHandler},
        },
        queries::{
            get_stock_adjustment::{GetStockAdjustmentHandler, GetStockAdjustmentQuery},
            get_stock_disposal::{GetStockDisposalHandler, GetStockDisposalQuery},
            get_store::{GetStoreHandler, GetStoreQuery},
            get_warehouse::{GetWarehouseHandler, GetWarehouseQuery},
            get_work_center::{GetWorkCenterHandler, GetWorkCenterQuery},
            list_stock_adjustments::{
                DEFAULT_LIMIT as SA_DEFAULT_LIMIT, ListStockAdjustmentsHandler,
                ListStockAdjustmentsQuery,
            },
            list_stock_disposals::{
                DEFAULT_LIMIT as SD_DEFAULT_LIMIT, ListStockDisposalsHandler,
                ListStockDisposalsQuery,
            },
            list_stores::{
                DEFAULT_LIMIT as STORE_DEFAULT_LIMIT, ListStoresHandler, ListStoresQuery,
            },
            list_warehouses::{
                DEFAULT_LIMIT as WH_DEFAULT_LIMIT, ListWarehousesHandler, ListWarehousesQuery,
            },
            list_work_centers::{
                DEFAULT_LIMIT as WC_DEFAULT_LIMIT, ListWorkCentersHandler, ListWorkCentersQuery,
            },
        },
    },
    infrastructure::repositories::{
        SqlxStockAdjustmentRepository, SqlxStockDisposalRepository, SqlxStoreRepository,
        SqlxWarehouseRepository, SqlxWorkCenterRepository,
    },
    presentation::dto::{
        CreateStockAdjustmentRequest, CreateStockDisposalRequest, CreateStoreRequest,
        CreateWarehouseRequest, CreateWorkCenterRequest, StockAdjustmentResponse,
        StockDisposalResponse, StoreResponse, UpdateStoreRequest, UpdateWarehouseRequest,
        UpdateWorkCenterRequest, WarehouseResponse, WorkCenterResponse,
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
            "/api/v1/inventory/stock-adjustments",
            get(list_stock_adjustments).post(create_stock_adjustment),
        )
        .route(
            "/api/v1/inventory/stock-adjustments/{id}",
            get(get_stock_adjustment),
        )
        .route(
            "/api/v1/inventory/stock-disposals",
            get(list_stock_disposals).post(create_stock_disposal),
        )
        .route(
            "/api/v1/inventory/stock-disposals/{id}",
            get(get_stock_disposal),
        )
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
        .route(
            "/api/v1/inventory/work-centers",
            get(list_work_centers).post(create_work_center),
        )
        .route(
            "/api/v1/inventory/work-centers/{id}",
            get(get_work_center)
                .put(update_work_center)
                .delete(delete_work_center),
        )
}

async fn create_store(
    State(state): State<AppState>,
    Json(req): Json<CreateStoreRequest>,
) -> Result<(StatusCode, Json<ApiResponse<StoreResponse>>), AppError> {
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

async fn create_work_center(
    State(state): State<AppState>,
    Json(req): Json<CreateWorkCenterRequest>,
) -> Result<(StatusCode, Json<ApiResponse<WorkCenterResponse>>), AppError> {
    let repo = SqlxWorkCenterRepository::new(state.pool.clone());
    let item = CreateWorkCenterHandler::new(&repo)
        .handle(CreateWorkCenterCommand {
            code: req.code,
            name: req.name,
            description: req.description,
        })
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(WorkCenterResponse::from(&item))),
    ))
}

async fn get_work_center(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<WorkCenterResponse>>, AppError> {
    let id =
        Uuid::parse_str(&id).map_err(|_| AppError::validation("id work center tidak valid"))?;
    let repo = SqlxWorkCenterRepository::new(state.pool.clone());
    let item = GetWorkCenterHandler::new(&repo)
        .handle(GetWorkCenterQuery { id })
        .await?;
    Ok(Json(ApiResponse::ok(WorkCenterResponse::from(&item))))
}

async fn list_work_centers(
    State(state): State<AppState>,
    Query(params): Query<ListWorkCentersParams>,
) -> Result<Json<ApiResponse<Vec<WorkCenterResponse>>>, AppError> {
    let repo = SqlxWorkCenterRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(WC_DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);
    let items = ListWorkCentersHandler::new(&repo)
        .handle(ListWorkCentersQuery { limit, offset })
        .await?;
    let data: Vec<WorkCenterResponse> = items.iter().map(WorkCenterResponse::from).collect();
    Ok(Json(ApiResponse::ok(data)))
}

async fn update_work_center(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateWorkCenterRequest>,
) -> Result<Json<ApiResponse<WorkCenterResponse>>, AppError> {
    let id =
        Uuid::parse_str(&id).map_err(|_| AppError::validation("id work center tidak valid"))?;
    let repo = SqlxWorkCenterRepository::new(state.pool.clone());
    let item = UpdateWorkCenterHandler::new(&repo)
        .handle(UpdateWorkCenterCommand {
            id,
            code: req.code,
            name: req.name,
            description: req.description,
            is_active: req.is_active,
        })
        .await?;
    Ok(Json(ApiResponse::ok(WorkCenterResponse::from(&item))))
}

async fn delete_work_center(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id =
        Uuid::parse_str(&id).map_err(|_| AppError::validation("id work center tidak valid"))?;
    let repo = SqlxWorkCenterRepository::new(state.pool.clone());
    DeleteWorkCenterHandler::new(&repo)
        .handle(DeleteWorkCenterCommand { id })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(serde::Deserialize)]
struct ListWorkCentersParams {
    limit: Option<u32>,
    offset: Option<u32>,
}

async fn create_stock_adjustment(
    State(state): State<AppState>,
    Json(req): Json<CreateStockAdjustmentRequest>,
) -> Result<(StatusCode, Json<ApiResponse<StockAdjustmentResponse>>), AppError> {
    let repo = SqlxStockAdjustmentRepository::new(state.pool.clone());
    let item = CreateStockAdjustmentHandler::new(&repo)
        .handle(CreateStockAdjustmentCommand {
            warehouse_id: req.warehouse_id,
            product_id: req.product_id,
            quantity: req.quantity,
            reason: req.reason,
            reference_number: req.reference_number,
            adjusted_by: req.adjusted_by,
            notes: req.notes,
        })
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(StockAdjustmentResponse::from(&item))),
    ))
}

async fn get_stock_adjustment(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<StockAdjustmentResponse>>, AppError> {
    let id = Uuid::parse_str(&id)
        .map_err(|_| AppError::validation("id stock adjustment tidak valid"))?;
    let repo = SqlxStockAdjustmentRepository::new(state.pool.clone());
    let item = GetStockAdjustmentHandler::new(&repo)
        .handle(GetStockAdjustmentQuery { id })
        .await?;
    Ok(Json(ApiResponse::ok(StockAdjustmentResponse::from(&item))))
}

async fn list_stock_adjustments(
    State(state): State<AppState>,
    Query(params): Query<ListStockAdjustmentsParams>,
) -> Result<Json<ApiResponse<Vec<StockAdjustmentResponse>>>, AppError> {
    let repo = SqlxStockAdjustmentRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(SA_DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);
    let items = ListStockAdjustmentsHandler::new(&repo)
        .handle(ListStockAdjustmentsQuery { limit, offset })
        .await?;
    let data: Vec<StockAdjustmentResponse> =
        items.iter().map(StockAdjustmentResponse::from).collect();
    Ok(Json(ApiResponse::ok(data)))
}

#[derive(serde::Deserialize)]
struct ListStockAdjustmentsParams {
    limit: Option<u32>,
    offset: Option<u32>,
}

async fn create_stock_disposal(
    State(state): State<AppState>,
    Json(req): Json<CreateStockDisposalRequest>,
) -> Result<(StatusCode, Json<ApiResponse<StockDisposalResponse>>), AppError> {
    let repo = SqlxStockDisposalRepository::new(state.pool.clone());
    let item = CreateStockDisposalHandler::new(&repo)
        .handle(CreateStockDisposalCommand {
            warehouse_id: req.warehouse_id,
            product_id: req.product_id,
            quantity: req.quantity,
            reason: req.reason,
            reference_number: req.reference_number,
            disposed_by: req.disposed_by,
            notes: req.notes,
        })
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(StockDisposalResponse::from(&item))),
    ))
}

async fn get_stock_disposal(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<StockDisposalResponse>>, AppError> {
    let id =
        Uuid::parse_str(&id).map_err(|_| AppError::validation("id stock disposal tidak valid"))?;
    let repo = SqlxStockDisposalRepository::new(state.pool.clone());
    let item = GetStockDisposalHandler::new(&repo)
        .handle(GetStockDisposalQuery { id })
        .await?;
    Ok(Json(ApiResponse::ok(StockDisposalResponse::from(&item))))
}

async fn list_stock_disposals(
    State(state): State<AppState>,
    Query(params): Query<ListStockDisposalsParams>,
) -> Result<Json<ApiResponse<Vec<StockDisposalResponse>>>, AppError> {
    let repo = SqlxStockDisposalRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(SD_DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);
    let items = ListStockDisposalsHandler::new(&repo)
        .handle(ListStockDisposalsQuery { limit, offset })
        .await?;
    let data: Vec<StockDisposalResponse> = items.iter().map(StockDisposalResponse::from).collect();
    Ok(Json(ApiResponse::ok(data)))
}

#[derive(serde::Deserialize)]
struct ListStockDisposalsParams {
    limit: Option<u32>,
    offset: Option<u32>,
}
