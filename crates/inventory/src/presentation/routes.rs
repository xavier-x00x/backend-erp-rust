use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
};
use serde::Deserialize;
use shared::{error::AppError, response::ApiResponse, state::AppState, uow::UnitOfWork};
use uuid::Uuid;

use crate::{
    cqrs::{
        commands::{
            approve_stock_opname::{ApproveStockOpnameCommand, ApproveStockOpnameHandler},
            create_monthly_ap_balance::{
                CreateMonthlyApBalanceCommand, CreateMonthlyApBalanceHandler,
            },
            create_production_batch::{CreateProductionBatchCommand, CreateProductionBatchHandler},
            create_stock_adjustment::{CreateStockAdjustmentCommand, CreateStockAdjustmentHandler},
            create_stock_disposal::{CreateStockDisposalCommand, CreateStockDisposalHandler},
            create_stock_opname::{CreateStockOpnameCommand, CreateStockOpnameHandler},
            create_store::{CreateStoreCommand, CreateStoreHandler},
            create_warehouse::{CreateWarehouseCommand, CreateWarehouseHandler},
            create_work_center::{CreateWorkCenterCommand, CreateWorkCenterHandler},
            delete_store::{DeleteStoreCommand, DeleteStoreHandler},
            delete_warehouse::{DeleteWarehouseCommand, DeleteWarehouseHandler},
            delete_work_center::{DeleteWorkCenterCommand, DeleteWorkCenterHandler},
            update_production_batch_status::{
                UpdateProductionBatchStatusCommand, UpdateProductionBatchStatusHandler,
            },
            update_store::{UpdateStoreCommand, UpdateStoreHandler},
            update_warehouse::{UpdateWarehouseCommand, UpdateWarehouseHandler},
            update_work_center::{UpdateWorkCenterCommand, UpdateWorkCenterHandler},
        },
        queries::{
            get_monthly_ap_balance::{GetMonthlyApBalanceHandler, GetMonthlyApBalanceQuery},
            get_production_batch::{GetProductionBatchHandler, GetProductionBatchQuery},
            get_stock_adjustment::{GetStockAdjustmentHandler, GetStockAdjustmentQuery},
            get_stock_disposal::{GetStockDisposalHandler, GetStockDisposalQuery},
            get_stock_opname::{GetStockOpnameHandler, GetStockOpnameQuery},
            get_store::{GetStoreHandler, GetStoreQuery},
            get_warehouse::{GetWarehouseHandler, GetWarehouseQuery},
            get_work_center::{GetWorkCenterHandler, GetWorkCenterQuery},
            list_monthly_ap_balances::{
                DEFAULT_LIMIT as MA_DEFAULT_LIMIT, ListMonthlyApBalancesHandler,
                ListMonthlyApBalancesQuery,
            },
            list_production_batches::{
                DEFAULT_LIMIT as PB_DEFAULT_LIMIT, ListProductionBatchesHandler,
                ListProductionBatchesQuery,
            },
            list_stock_adjustments::{
                DEFAULT_LIMIT as SA_DEFAULT_LIMIT, ListStockAdjustmentsHandler,
                ListStockAdjustmentsQuery,
            },
            list_stock_disposals::{
                DEFAULT_LIMIT as SD_DEFAULT_LIMIT, ListStockDisposalsHandler,
                ListStockDisposalsQuery,
            },
            list_stock_opnames::{
                DEFAULT_LIMIT as SO_DEFAULT_LIMIT, ListStockOpnamesHandler, ListStockOpnamesQuery,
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
        SqlxMonthlyApBalanceRepository, SqlxProductionBatchRepository,
        SqlxStockAdjustmentRepository, SqlxStockDisposalRepository, SqlxStockOpnameRepository,
        SqlxStockRepository, SqlxStoreRepository, SqlxWarehouseRepository,
        SqlxWorkCenterRepository,
    },
    presentation::dto::{
        CreateMonthlyApBalanceRequest, CreateProductionBatchRequest, CreateStockAdjustmentRequest,
        CreateStockDisposalRequest, CreateStockOpnameRequest, CreateStoreRequest,
        CreateWarehouseRequest, CreateWorkCenterRequest, MonthlyApBalanceResponse,
        ProductionBatchResponse, StockAdjustmentResponse, StockDisposalResponse,
        StockOpnameResponse, StoreResponse, UpdateStoreRequest, UpdateWarehouseRequest,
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
            "/api/v1/inventory/monthly-ap-balances",
            get(list_monthly_ap_balances).post(create_monthly_ap_balance),
        )
        .route(
            "/api/v1/inventory/monthly-ap-balances/{id}",
            get(get_monthly_ap_balance),
        )
        .route(
            "/api/v1/inventory/production-batches",
            get(list_production_batches).post(create_production_batch),
        )
        .route(
            "/api/v1/inventory/production-batches/{id}",
            get(get_production_batch),
        )
        .route(
            "/api/v1/inventory/production-batches/{id}/status",
            post(update_production_batch_status),
        )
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
            "/api/v1/inventory/stock-opnames",
            get(list_stock_opnames).post(create_stock_opname),
        )
        .route(
            "/api/v1/inventory/stock-opnames/{id}",
            get(get_stock_opname),
        )
        .route(
            "/api/v1/inventory/stock-opnames/{id}/approve",
            post(approve_stock_opname),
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
    let adjustment_repo = SqlxStockAdjustmentRepository::new(state.pool.clone());
    let stock_repo = SqlxStockRepository::with_pool(state.pool.clone());
    let mut uow = UnitOfWork::begin(&state.pool).await?;
    let item = CreateStockAdjustmentHandler::new(&adjustment_repo, &stock_repo)
        .handle(
            &mut uow,
            CreateStockAdjustmentCommand {
                warehouse_id: req.warehouse_id,
                product_id: req.product_id,
                quantity: req.quantity,
                reason: req.reason,
                reference_number: req.reference_number,
                adjusted_by: req.adjusted_by,
                notes: req.notes,
            },
        )
        .await?;
    uow.commit().await?;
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
    let disposal_repo = SqlxStockDisposalRepository::new(state.pool.clone());
    let stock_repo = SqlxStockRepository::with_pool(state.pool.clone());
    let mut uow = UnitOfWork::begin(&state.pool).await?;
    let item = CreateStockDisposalHandler::new(&disposal_repo, &stock_repo)
        .handle(
            &mut uow,
            CreateStockDisposalCommand {
                warehouse_id: req.warehouse_id,
                product_id: req.product_id,
                quantity: req.quantity,
                reason: req.reason,
                reference_number: req.reference_number,
                disposed_by: req.disposed_by,
                notes: req.notes,
            },
        )
        .await?;
    uow.commit().await?;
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

async fn create_stock_opname(
    State(state): State<AppState>,
    Json(req): Json<CreateStockOpnameRequest>,
) -> Result<(StatusCode, Json<ApiResponse<StockOpnameResponse>>), AppError> {
    let repo = SqlxStockOpnameRepository::new(state.pool.clone());
    let item = CreateStockOpnameHandler::new(&repo)
        .handle(CreateStockOpnameCommand {
            warehouse_id: req.warehouse_id,
            product_id: req.product_id,
            physical_count: req.physical_count,
            system_count: req.system_count,
            checked_by: req.checked_by,
            notes: req.notes,
        })
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(StockOpnameResponse::from(&item))),
    ))
}

async fn get_stock_opname(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<StockOpnameResponse>>, AppError> {
    let id =
        Uuid::parse_str(&id).map_err(|_| AppError::validation("id stock opname tidak valid"))?;
    let repo = SqlxStockOpnameRepository::new(state.pool.clone());
    let item = GetStockOpnameHandler::new(&repo)
        .handle(GetStockOpnameQuery { id })
        .await?;
    Ok(Json(ApiResponse::ok(StockOpnameResponse::from(&item))))
}

async fn list_stock_opnames(
    State(state): State<AppState>,
    Query(params): Query<ListStockOpnamesParams>,
) -> Result<Json<ApiResponse<Vec<StockOpnameResponse>>>, AppError> {
    let repo = SqlxStockOpnameRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(SO_DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);
    let items = ListStockOpnamesHandler::new(&repo)
        .handle(ListStockOpnamesQuery { limit, offset })
        .await?;
    let data: Vec<StockOpnameResponse> = items.iter().map(StockOpnameResponse::from).collect();
    Ok(Json(ApiResponse::ok(data)))
}

#[derive(serde::Deserialize)]
struct ListStockOpnamesParams {
    limit: Option<u32>,
    offset: Option<u32>,
}

async fn create_production_batch(
    State(state): State<AppState>,
    Json(req): Json<CreateProductionBatchRequest>,
) -> Result<(StatusCode, Json<ApiResponse<ProductionBatchResponse>>), AppError> {
    let repo = SqlxProductionBatchRepository::new(state.pool.clone());
    let item = CreateProductionBatchHandler::new(&repo)
        .handle(CreateProductionBatchCommand {
            product_id: req.product_id,
            batch_number: req.batch_number,
            quantity_planned: req.quantity_planned,
            quantity_produced: req.quantity_produced.unwrap_or(0),
            start_date: req.start_date,
            end_date: req.end_date,
            work_center_id: req.work_center_id,
        })
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(ProductionBatchResponse::from(&item))),
    ))
}

async fn get_production_batch(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<ProductionBatchResponse>>, AppError> {
    let id = Uuid::parse_str(&id)
        .map_err(|_| AppError::validation("id production batch tidak valid"))?;
    let repo = SqlxProductionBatchRepository::new(state.pool.clone());
    let item = GetProductionBatchHandler::new(&repo)
        .handle(GetProductionBatchQuery { id })
        .await?;
    Ok(Json(ApiResponse::ok(ProductionBatchResponse::from(&item))))
}

async fn list_production_batches(
    State(state): State<AppState>,
    Query(params): Query<ListProductionBatchesParams>,
) -> Result<Json<ApiResponse<Vec<ProductionBatchResponse>>>, AppError> {
    let repo = SqlxProductionBatchRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(PB_DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);
    let items = ListProductionBatchesHandler::new(&repo)
        .handle(ListProductionBatchesQuery { limit, offset })
        .await?;
    let data: Vec<ProductionBatchResponse> =
        items.iter().map(ProductionBatchResponse::from).collect();
    Ok(Json(ApiResponse::ok(data)))
}

#[derive(serde::Deserialize)]
struct ListProductionBatchesParams {
    limit: Option<u32>,
    offset: Option<u32>,
}

async fn create_monthly_ap_balance(
    State(state): State<AppState>,
    Json(req): Json<CreateMonthlyApBalanceRequest>,
) -> Result<(StatusCode, Json<ApiResponse<MonthlyApBalanceResponse>>), AppError> {
    let repo = SqlxMonthlyApBalanceRepository::new(state.pool.clone());
    let item = CreateMonthlyApBalanceHandler::new(&repo)
        .handle(CreateMonthlyApBalanceCommand {
            warehouse_id: req.warehouse_id,
            month: req.month,
            total_amount: req.total_amount,
            paid_amount: req.paid_amount,
        })
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(MonthlyApBalanceResponse::from(&item))),
    ))
}

async fn get_monthly_ap_balance(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<MonthlyApBalanceResponse>>, AppError> {
    let id = Uuid::parse_str(&id)
        .map_err(|_| AppError::validation("id monthly ap balance tidak valid"))?;
    let repo = SqlxMonthlyApBalanceRepository::new(state.pool.clone());
    let item = GetMonthlyApBalanceHandler::new(&repo)
        .handle(GetMonthlyApBalanceQuery { id })
        .await?;
    Ok(Json(ApiResponse::ok(MonthlyApBalanceResponse::from(&item))))
}

async fn list_monthly_ap_balances(
    State(state): State<AppState>,
    Query(params): Query<ListMonthlyApBalancesParams>,
) -> Result<Json<ApiResponse<Vec<MonthlyApBalanceResponse>>>, AppError> {
    let repo = SqlxMonthlyApBalanceRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(MA_DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);
    let items = ListMonthlyApBalancesHandler::new(&repo)
        .handle(ListMonthlyApBalancesQuery { limit, offset })
        .await?;
    let data: Vec<MonthlyApBalanceResponse> =
        items.iter().map(MonthlyApBalanceResponse::from).collect();
    Ok(Json(ApiResponse::ok(data)))
}

#[derive(serde::Deserialize)]
struct ListMonthlyApBalancesParams {
    limit: Option<u32>,
    offset: Option<u32>,
}

#[derive(Deserialize)]
struct ApproveStockOpnameRequest {
    checked_by: Option<Uuid>,
}

async fn approve_stock_opname(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<ApproveStockOpnameRequest>,
) -> Result<Json<ApiResponse<StockOpnameResponse>>, AppError> {
    let id =
        Uuid::parse_str(&id).map_err(|_| AppError::validation("id stock opname tidak valid"))?;
    let opname_repo = SqlxStockOpnameRepository::new(state.pool.clone());
    let stock_repo = SqlxStockRepository::with_pool(state.pool.clone());
    let mut uow = UnitOfWork::begin(&state.pool).await?;
    let item = ApproveStockOpnameHandler::new(&opname_repo, &stock_repo)
        .handle(
            &mut uow,
            ApproveStockOpnameCommand {
                opname_id: id,
                checked_by: req.checked_by,
            },
        )
        .await?;
    uow.commit().await?;
    Ok(Json(ApiResponse::ok(StockOpnameResponse::from(&item))))
}

#[derive(Deserialize)]
struct UpdateProductionBatchStatusRequest {
    status: String,
    quantity_produced: Option<i32>,
}

async fn update_production_batch_status(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateProductionBatchStatusRequest>,
) -> Result<Json<ApiResponse<ProductionBatchResponse>>, AppError> {
    let id =
        Uuid::parse_str(&id).map_err(|_| AppError::validation("id batch produksi tidak valid"))?;
    let batch_repo = SqlxProductionBatchRepository::new(state.pool.clone());
    let stock_repo = SqlxStockRepository::with_pool(state.pool.clone());
    let mut uow = UnitOfWork::begin(&state.pool).await?;
    let item = UpdateProductionBatchStatusHandler::new(&batch_repo, &stock_repo)
        .handle(
            &mut uow,
            UpdateProductionBatchStatusCommand {
                batch_id: id,
                status: req.status,
                quantity_produced: req.quantity_produced,
            },
        )
        .await?;
    uow.commit().await?;
    Ok(Json(ApiResponse::ok(ProductionBatchResponse::from(&item))))
}
