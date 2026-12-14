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
            approve_production_plan::{ApproveProductionPlanCommand, ApproveProductionPlanHandler},
            approve_stock_opname::{ApproveStockOpnameCommand, ApproveStockOpnameHandler},
            approve_stock_transfer_planning::{
                ApproveStockTransferPlanningCommand, ApproveStockTransferPlanningHandler,
            },
            calculate_production_plan::{
                CalculateProductionPlanCommand, CalculateProductionPlanHandler,
            },
            calculate_stock_transfer_planning::{
                CalculateStockTransferPlanningCommand, CalculateStockTransferPlanningHandler,
            },
            cancel_stock_transfer::{CancelStockTransferCommand, CancelStockTransferHandler},
            create_monthly_ap_balance::{
                CreateMonthlyApBalanceCommand, CreateMonthlyApBalanceHandler,
            },
            create_production_batch::{CreateProductionBatchCommand, CreateProductionBatchHandler},
            create_return_stock_transfer::{
                CreateReturnStockTransferCommand, CreateReturnStockTransferHandler,
                CreateReturnStockTransferItemInput,
            },
            create_stock_adjustment::{CreateStockAdjustmentCommand, CreateStockAdjustmentHandler},
            create_stock_disposal::{CreateStockDisposalCommand, CreateStockDisposalHandler},
            create_stock_opname::{CreateStockOpnameCommand, CreateStockOpnameHandler},
            create_stock_transfer::{CreateStockTransferCommand, CreateStockTransferHandler},
            create_store::{CreateStoreCommand, CreateStoreHandler},
            create_warehouse::{CreateWarehouseCommand, CreateWarehouseHandler},
            create_work_center::{CreateWorkCenterCommand, CreateWorkCenterHandler},
            delete_store::{DeleteStoreCommand, DeleteStoreHandler},
            delete_warehouse::{DeleteWarehouseCommand, DeleteWarehouseHandler},
            delete_work_center::{DeleteWorkCenterCommand, DeleteWorkCenterHandler},
            ignore_production_plan::{IgnoreProductionPlanCommand, IgnoreProductionPlanHandler},
            ignore_stock_transfer_planning::{
                IgnoreStockTransferPlanningCommand, IgnoreStockTransferPlanningHandler,
            },
            receive_stock_transfer::{ReceiveStockTransferCommand, ReceiveStockTransferHandler},
            ship_stock_transfer::{ShipStockTransferCommand, ShipStockTransferHandler},
            update_production_batch_status::{
                UpdateProductionBatchStatusCommand, UpdateProductionBatchStatusHandler,
            },
            update_production_plan::{UpdateProductionPlanCommand, UpdateProductionPlanHandler},
            update_stock_transfer_planning::{
                UpdateStockTransferPlanningCommand, UpdateStockTransferPlanningHandler,
            },
            update_store::{UpdateStoreCommand, UpdateStoreHandler},
            update_warehouse::{UpdateWarehouseCommand, UpdateWarehouseHandler},
            update_work_center::{UpdateWorkCenterCommand, UpdateWorkCenterHandler},
        },
        queries::{
            get_dead_stock_report::{GetDeadStockReportHandler, GetDeadStockReportQuery},
            get_low_stock_alerts::{GetLowStockAlertsHandler, GetLowStockAlertsQuery},
            get_monthly_ap_balance::{GetMonthlyApBalanceHandler, GetMonthlyApBalanceQuery},
            get_production_batch::{GetProductionBatchHandler, GetProductionBatchQuery},
            get_production_plan::{GetProductionPlanHandler, GetProductionPlanQuery},
            get_stock_adjustment::{GetStockAdjustmentHandler, GetStockAdjustmentQuery},
            get_stock_disposal::{GetStockDisposalHandler, GetStockDisposalQuery},
            get_stock_movement::{GetStockMovementHandler, GetStockMovementQuery},
            get_stock_opname::{GetStockOpnameHandler, GetStockOpnameQuery},
            get_stock_transfer::{GetStockTransferHandler, GetStockTransferQuery},
            get_stock_transfer_planning::{
                GetStockTransferPlanningHandler, GetStockTransferPlanningQuery,
            },
            get_stock_valuation::{GetStockValuationHandler, GetStockValuationQuery},
            get_store::{GetStoreHandler, GetStoreQuery},
            get_unfulfilled_transfers::{
                GetUnfulfilledTransfersHandler, GetUnfulfilledTransfersQuery,
            },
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
            list_production_plans::{
                GetAllProductionPlansHandler, GetAllProductionPlansQuery,
                GetPendingProductionPlansHandler, GetPendingProductionPlansQuery,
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
            list_stock_transfer_plannings::{
                GetAllStockTransferPlanningsHandler, GetAllStockTransferPlanningsQuery,
                GetPendingStockTransferPlanningsHandler, GetPendingStockTransferPlanningsQuery,
            },
            list_stock_transfers::{ListStockTransfersHandler, ListStockTransfersQuery},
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
        SqlxInventoryReportRepository, SqlxInventoryStockRepository,
        SqlxMonthlyApBalanceRepository, SqlxProductionBatchRepository,
        SqlxProductionPlanRepository, SqlxStockAdjustmentRepository, SqlxStockDisposalRepository,
        SqlxStockOpnameRepository, SqlxStockRepository, SqlxStockTransferPlanningRepository,
        SqlxStockTransferRepository, SqlxStoreRepository, SqlxWarehouseRepository,
        SqlxWorkCenterRepository,
    },
    presentation::dto::{
        CreateMonthlyApBalanceRequest, CreateProductionBatchRequest, CreateStockAdjustmentRequest,
        CreateStockDisposalRequest, CreateStockOpnameRequest, CreateStockTransferRequest,
        CreateStoreRequest, CreateWarehouseRequest, CreateWorkCenterRequest,
        MonthlyApBalanceResponse, ProductionBatchResponse, ReceiveStockTransferRequest,
        ShipStockTransferRequest, StockAdjustmentResponse, StockDisposalResponse,
        StockOpnameResponse, StockTransferResponse, StoreResponse, UpdateStoreRequest,
        UpdateWarehouseRequest, UpdateWorkCenterRequest, WarehouseResponse, WorkCenterResponse,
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
            "/api/v1/inventory/production-plans/calculate",
            post(calculate_production_plan),
        )
        .route(
            "/api/v1/inventory/production-plans/pending",
            get(list_pending_production_plans),
        )
        .route(
            "/api/v1/inventory/production-plans/approve",
            post(approve_production_plan),
        )
        .route(
            "/api/v1/inventory/production-plans/ignore",
            post(ignore_production_plan),
        )
        .route(
            "/api/v1/inventory/production-plans/{id}",
            get(get_production_plan).put(update_production_plan),
        )
        .route(
            "/api/v1/inventory/production-plans",
            get(list_production_plans),
        )
        .route(
            "/api/v1/inventory/stock-transfer-plans/calculate",
            post(calculate_stock_transfer_planning),
        )
        .route(
            "/api/v1/inventory/stock-transfer-plans/pending",
            get(list_pending_stock_transfer_plannings),
        )
        .route(
            "/api/v1/inventory/stock-transfer-plans/approve",
            post(approve_stock_transfer_planning),
        )
        .route(
            "/api/v1/inventory/stock-transfer-plans/ignore",
            post(ignore_stock_transfer_planning),
        )
        .route(
            "/api/v1/inventory/stock-transfer-plans/{id}",
            get(get_stock_transfer_planning).put(update_stock_transfer_planning),
        )
        .route(
            "/api/v1/inventory/stock-transfer-plans",
            get(list_stock_transfer_plannings),
        )
        .route(
            "/api/v1/inventory/reports/stock-valuation",
            get(report_stock_valuation),
        )
        .route(
            "/api/v1/inventory/reports/stock-movement",
            get(report_stock_movement),
        )
        .route("/api/v1/inventory/reports/low-stock", get(report_low_stock))
        .route(
            "/api/v1/inventory/reports/unfulfilled-transfers",
            get(report_unfulfilled_transfers),
        )
        .route(
            "/api/v1/inventory/reports/dead-stock",
            get(report_dead_stock),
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
        .route(
            "/api/v1/inventory/stock-transfers",
            get(list_stock_transfers).post(create_stock_transfer),
        )
        .route(
            "/api/v1/inventory/stock-transfers/{id}",
            get(get_stock_transfer),
        )
        .route(
            "/api/v1/inventory/stock-transfers/{id}/ship",
            post(ship_stock_transfer),
        )
        .route(
            "/api/v1/inventory/stock-transfers/{id}/receive",
            post(receive_stock_transfer),
        )
        .route(
            "/api/v1/inventory/stock-transfers/{id}/cancel",
            post(cancel_stock_transfer),
        )
        .route(
            "/api/v1/inventory/stock-transfers/{id}/create-return",
            post(create_return_stock_transfer),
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
    let inventory_repo = SqlxInventoryStockRepository::new(state.pool.clone());
    let mut uow = UnitOfWork::begin(&state.pool).await?;
    let item = CreateStockAdjustmentHandler::new(&adjustment_repo, &inventory_repo)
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
    let inventory_repo = SqlxInventoryStockRepository::new(state.pool.clone());
    let mut uow = UnitOfWork::begin(&state.pool).await?;
    let item = CreateStockDisposalHandler::new(&disposal_repo, &inventory_repo)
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
            quantity_produced: req
                .quantity_produced
                .unwrap_or_else(|| bigdecimal::BigDecimal::from(0)),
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
    let inventory_repo = SqlxInventoryStockRepository::new(state.pool.clone());
    let mut uow = UnitOfWork::begin(&state.pool).await?;
    let item = ApproveStockOpnameHandler::new(&opname_repo, &inventory_repo)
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
    quantity_produced: Option<bigdecimal::BigDecimal>,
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
    let inventory_repo = SqlxInventoryStockRepository::new(state.pool.clone());
    let mut uow = UnitOfWork::begin(&state.pool).await?;
    let item = UpdateProductionBatchStatusHandler::new(&batch_repo, &stock_repo, &inventory_repo)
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

async fn create_stock_transfer(
    State(state): State<AppState>,
    Json(req): Json<CreateStockTransferRequest>,
) -> Result<(StatusCode, Json<ApiResponse<StockTransferResponse>>), AppError> {
    let transfer_repo = SqlxStockTransferRepository::new(state.pool.clone());
    let warehouse_repo = SqlxWarehouseRepository::new(state.pool.clone());
    let number_seq_repo = system::infrastructure::repositories::number_sequence_repository::SqlxNumberSequenceRepository::new();
    let mut uow = UnitOfWork::begin(&state.pool).await?;
    let items: Vec<crate::cqrs::commands::create_stock_transfer::CreateStockTransferItemInput> =
        req.items
            .into_iter()
            .map(
                |i| crate::cqrs::commands::create_stock_transfer::CreateStockTransferItemInput {
                    product_id: i.product_id,
                    product_name: i.product_name,
                    uom_id: i.uom_id,
                    uom_code: i.uom_code,
                    qty_requested: i.qty_requested,
                    qty_sent: i.qty_sent,
                    notes: i.notes,
                },
            )
            .collect();
    let transfer =
        CreateStockTransferHandler::new(&transfer_repo, &warehouse_repo, &number_seq_repo)
            .handle(
                &mut uow,
                CreateStockTransferCommand {
                    from_warehouse_id: req.from_warehouse_id,
                    to_warehouse_id: req.to_warehouse_id,
                    transfer_date: req.transfer_date,
                    driver_name: req.driver_name,
                    vehicle_number: req.vehicle_number,
                    notes: req.notes,
                    items,
                },
            )
            .await?;
    uow.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(StockTransferResponse::from(&transfer))),
    ))
}

async fn get_stock_transfer(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<StockTransferResponse>>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id transfer tidak valid"))?;
    let repo = SqlxStockTransferRepository::new(state.pool.clone());
    let item = GetStockTransferHandler::new(&repo)
        .handle(GetStockTransferQuery { id })
        .await?
        .ok_or_else(|| AppError::not_found("surat jalan tidak ditemukan"))?;
    Ok(Json(ApiResponse::ok(StockTransferResponse::from(&item))))
}

#[derive(serde::Deserialize)]
struct StockTransferListParams {
    warehouse_id: Option<Uuid>,
    status: Option<String>,
    start_date: Option<String>,
    end_date: Option<String>,
    limit: Option<u32>,
    offset: Option<u32>,
}

async fn list_stock_transfers(
    State(state): State<AppState>,
    Query(params): Query<StockTransferListParams>,
) -> Result<Json<ApiResponse<Vec<StockTransferResponse>>>, AppError> {
    let repo = SqlxStockTransferRepository::new(state.pool.clone());
    let filter = crate::domain::report_filter::StockTransferListFilter {
        warehouse_id: params.warehouse_id,
        status: params.status,
        start_date: params.start_date.as_deref().and_then(parse_date_start),
        end_date: params.end_date.as_deref().and_then(parse_date_end),
        limit: params.limit,
        offset: params.offset,
    };
    let (items, total) = ListStockTransfersHandler::new(&repo)
        .handle(ListStockTransfersQuery(filter.clone()))
        .await?;
    let limit = filter.meta_limit(total);
    let page = filter.offset() / limit + 1;
    let data: Vec<StockTransferResponse> = items.iter().map(StockTransferResponse::from).collect();
    Ok(Json(ApiResponse::with_meta(
        data,
        shared::response::Meta::new(page, limit, total),
    )))
}

async fn ship_stock_transfer(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<ShipStockTransferRequest>,
) -> Result<Json<ApiResponse<StockTransferResponse>>, AppError> {
    let transfer_id =
        Uuid::parse_str(&id).map_err(|_| AppError::validation("id transfer tidak valid"))?;
    let transfer_repo = SqlxStockTransferRepository::new(state.pool.clone());
    let stock_repo = SqlxInventoryStockRepository::new(state.pool.clone());
    let mut uow = UnitOfWork::begin(&state.pool).await?;
    let items = req
        .items
        .unwrap_or_default()
        .into_iter()
        .map(
            |i| crate::cqrs::commands::ship_stock_transfer::ShipStockTransferItemInput {
                product_id: i.product_id,
                qty_sent: i.qty_sent,
                notes: i.notes,
            },
        )
        .collect();
    let transfer = ShipStockTransferHandler::new(&transfer_repo, &stock_repo)
        .handle(
            &mut uow,
            ShipStockTransferCommand {
                transfer_id,
                driver_name: req.driver_name,
                vehicle_number: req.vehicle_number,
                notes: req.notes,
                user_id: req.user_id,
                items,
            },
        )
        .await?;
    uow.commit().await?;
    Ok(Json(ApiResponse::ok(StockTransferResponse::from(
        &transfer,
    ))))
}

/// Go mengembalikan hasil penerimaan sebagai `{ transfer, return_transfer }`.
#[derive(serde::Serialize)]
struct ReceiveStockTransferResponse {
    transfer: StockTransferResponse,
    return_transfer: Option<StockTransferResponse>,
}

async fn receive_stock_transfer(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<ReceiveStockTransferRequest>,
) -> Result<Json<ApiResponse<ReceiveStockTransferResponse>>, AppError> {
    let transfer_id =
        Uuid::parse_str(&id).map_err(|_| AppError::validation("id transfer tidak valid"))?;
    let transfer_repo = SqlxStockTransferRepository::new(state.pool.clone());
    let stock_repo = SqlxInventoryStockRepository::new(state.pool.clone());
    let number_seq_repo = system::infrastructure::repositories::number_sequence_repository::SqlxNumberSequenceRepository::new();
    let mut uow = UnitOfWork::begin(&state.pool).await?;
    let items = req
        .items
        .into_iter()
        .map(
            |i| crate::cqrs::commands::receive_stock_transfer::ReceiveStockTransferItemInput {
                product_id: i.product_id,
                qty_received: i.qty_received,
                qty_damaged: i
                    .qty_damaged
                    .unwrap_or_else(|| bigdecimal::BigDecimal::from(0)),
                notes: i.notes,
            },
        )
        .collect();
    let result = ReceiveStockTransferHandler::new(&transfer_repo, &stock_repo, &number_seq_repo)
        .handle(
            &mut uow,
            ReceiveStockTransferCommand {
                transfer_id,
                user_id: req.user_id,
                items,
            },
        )
        .await?;
    uow.commit().await?;
    Ok(Json(ApiResponse::ok(ReceiveStockTransferResponse {
        transfer: StockTransferResponse::from(&result.transfer),
        return_transfer: result
            .return_transfer
            .as_ref()
            .map(StockTransferResponse::from),
    })))
}

async fn cancel_stock_transfer(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let transfer_id =
        Uuid::parse_str(&id).map_err(|_| AppError::validation("id transfer tidak valid"))?;
    let transfer_repo = SqlxStockTransferRepository::new(state.pool.clone());
    let stock_repo = SqlxInventoryStockRepository::new(state.pool.clone());
    let mut uow = UnitOfWork::begin(&state.pool).await?;
    CancelStockTransferHandler::new(&transfer_repo, &stock_repo)
        .handle(
            &mut uow,
            CancelStockTransferCommand {
                transfer_id,
                user_id: None,
            },
        )
        .await?;
    uow.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(serde::Deserialize)]
struct CreateReturnStockTransferRequest {
    transfer_type: Option<String>,
    driver_name: Option<String>,
    vehicle_number: Option<String>,
    notes: Option<String>,
    items: Option<Vec<CreateReturnStockTransferItemRequest>>,
}

#[derive(serde::Deserialize)]
struct CreateReturnStockTransferItemRequest {
    product_id: Uuid,
    qty_return: bigdecimal::BigDecimal,
    expiry_date: Option<String>,
    batch_number: Option<String>,
    return_reason: Option<String>,
    notes: Option<String>,
}

async fn create_return_stock_transfer(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<CreateReturnStockTransferRequest>,
) -> Result<(StatusCode, Json<ApiResponse<StockTransferResponse>>), AppError> {
    let original_transfer_id =
        Uuid::parse_str(&id).map_err(|_| AppError::validation("id transfer tidak valid"))?;
    let transfer_repo = SqlxStockTransferRepository::new(state.pool.clone());
    let number_seq_repo = system::infrastructure::repositories::number_sequence_repository::SqlxNumberSequenceRepository::new();
    let mut uow = UnitOfWork::begin(&state.pool).await?;
    let items = req
        .items
        .unwrap_or_default()
        .into_iter()
        .map(|i| CreateReturnStockTransferItemInput {
            product_id: i.product_id,
            qty_return: i.qty_return,
            expiry_date: i.expiry_date.and_then(|s| {
                use std::str::FromStr;
                jiff::Timestamp::from_str(&s).ok()
            }),
            batch_number: i.batch_number,
            return_reason: i.return_reason,
            notes: i.notes,
        })
        .collect();
    let transfer = CreateReturnStockTransferHandler::new(&transfer_repo, &number_seq_repo)
        .handle(
            &mut uow,
            CreateReturnStockTransferCommand {
                original_transfer_id,
                transfer_type: req.transfer_type,
                driver_name: req.driver_name,
                vehicle_number: req.vehicle_number,
                notes: req.notes,
                items,
            },
        )
        .await?;
    uow.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(StockTransferResponse::from(&transfer))),
    ))
}

#[derive(serde::Deserialize)]
struct CalculateProductionPlanRequest {
    warehouse_id: Uuid,
    date: Option<String>,
    force_recal: Option<bool>,
}

async fn calculate_production_plan(
    State(state): State<AppState>,
    Json(req): Json<CalculateProductionPlanRequest>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    let repo = SqlxProductionPlanRepository::new(state.pool.clone());
    CalculateProductionPlanHandler::new(&repo)
        .handle(CalculateProductionPlanCommand {
            warehouse_id: req.warehouse_id,
            date: req.date,
            force_recal: req.force_recal.unwrap_or(false),
        })
        .await?;
    Ok(Json(ApiResponse::ok(())))
}

#[derive(serde::Deserialize)]
struct ListPendingProductionPlansParams {
    warehouse_id: Option<Uuid>,
    work_center_id: Option<Uuid>,
}

async fn list_pending_production_plans(
    State(state): State<AppState>,
    Query(params): Query<ListPendingProductionPlansParams>,
) -> Result<Json<ApiResponse<Vec<crate::domain::production_plan::ProductionPlan>>>, AppError> {
    let repo = SqlxProductionPlanRepository::new(state.pool.clone());
    let items = GetPendingProductionPlansHandler::new(&repo)
        .handle(GetPendingProductionPlansQuery {
            warehouse_id: params.warehouse_id,
            work_center_id: params.work_center_id,
        })
        .await?;
    Ok(Json(ApiResponse::ok(items)))
}

#[derive(serde::Deserialize)]
struct ApproveProductionPlanRequest {
    plan_ids: Vec<Uuid>,
    user_id: Option<Uuid>,
}

async fn approve_production_plan(
    State(state): State<AppState>,
    Json(req): Json<ApproveProductionPlanRequest>,
) -> Result<Json<ApiResponse<Vec<Uuid>>>, AppError> {
    let plan_repo = SqlxProductionPlanRepository::new(state.pool.clone());
    let batch_repo = SqlxProductionBatchRepository::new(state.pool.clone());
    let number_seq_repo = system::infrastructure::repositories::number_sequence_repository::SqlxNumberSequenceRepository::new();
    let mut uow = UnitOfWork::begin(&state.pool).await?;
    let ids = ApproveProductionPlanHandler::new(&plan_repo, &batch_repo, &number_seq_repo)
        .handle(
            &mut uow,
            ApproveProductionPlanCommand {
                plan_ids: req.plan_ids,
                user_id: req.user_id,
            },
        )
        .await?;
    uow.commit().await?;
    Ok(Json(ApiResponse::ok(ids)))
}

#[derive(serde::Deserialize)]
struct IgnoreProductionPlanRequest {
    id: Uuid,
    user_id: Option<Uuid>,
}

async fn ignore_production_plan(
    State(state): State<AppState>,
    Json(req): Json<IgnoreProductionPlanRequest>,
) -> Result<Json<ApiResponse<crate::domain::production_plan::ProductionPlan>>, AppError> {
    let repo = SqlxProductionPlanRepository::new(state.pool.clone());
    let item = IgnoreProductionPlanHandler::new(&repo)
        .handle(IgnoreProductionPlanCommand {
            id: req.id,
            user_id: req.user_id,
        })
        .await?;
    Ok(Json(ApiResponse::ok(item)))
}

async fn get_production_plan(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<crate::domain::production_plan::ProductionPlan>>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id tidak valid"))?;
    let repo = SqlxProductionPlanRepository::new(state.pool.clone());
    let item = GetProductionPlanHandler::new(&repo)
        .handle(GetProductionPlanQuery { id })
        .await?
        .ok_or_else(|| AppError::not_found("rencana produksi tidak ditemukan"))?;
    Ok(Json(ApiResponse::ok(item)))
}

#[derive(serde::Deserialize)]
struct UpdateProductionPlanRequest {
    produce_qty: Option<bigdecimal::BigDecimal>,
    is_selected: Option<bool>,
}

async fn update_production_plan(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateProductionPlanRequest>,
) -> Result<Json<ApiResponse<crate::domain::production_plan::ProductionPlan>>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id tidak valid"))?;
    let repo = SqlxProductionPlanRepository::new(state.pool.clone());
    let item = UpdateProductionPlanHandler::new(&repo)
        .handle(UpdateProductionPlanCommand {
            id,
            produce_qty: req.produce_qty,
            is_selected: req.is_selected,
        })
        .await?;
    Ok(Json(ApiResponse::ok(item)))
}

#[derive(serde::Deserialize)]
struct ProductionPlanListParams {
    status: Option<String>,
    product_name: Option<String>,
    start_date: Option<String>,
    end_date: Option<String>,
    limit: Option<u32>,
    offset: Option<u32>,
}

async fn list_production_plans(
    State(state): State<AppState>,
    Query(params): Query<ProductionPlanListParams>,
) -> Result<Json<ApiResponse<Vec<crate::domain::production_plan::ProductionPlan>>>, AppError> {
    let repo = SqlxProductionPlanRepository::new(state.pool.clone());
    let filter = crate::domain::report_filter::DocumentListFilter {
        status: params.status,
        product_name: params.product_name,
        start_date: params.start_date.as_deref().and_then(parse_date_start),
        end_date: params.end_date.as_deref().and_then(parse_date_end),
        limit: params.limit,
        offset: params.offset,
    };
    let (items, total) = GetAllProductionPlansHandler::new(&repo)
        .handle(GetAllProductionPlansQuery(filter.clone()))
        .await?;
    let limit = filter.meta_limit(total);
    let page = filter.offset() / limit + 1;
    Ok(Json(ApiResponse::with_meta(
        items,
        shared::response::Meta::new(page, limit, total),
    )))
}

#[derive(serde::Deserialize)]
struct CalculateStockTransferPlanningRequest {
    store_id: Uuid,
    date: Option<String>,
    force_recal: Option<bool>,
}

async fn calculate_stock_transfer_planning(
    State(state): State<AppState>,
    Json(req): Json<CalculateStockTransferPlanningRequest>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    let repo = SqlxStockTransferPlanningRepository::new(state.pool.clone());
    CalculateStockTransferPlanningHandler::new(&repo)
        .handle(CalculateStockTransferPlanningCommand {
            store_id: req.store_id,
            date: req.date,
            force_recal: req.force_recal.unwrap_or(false),
        })
        .await?;
    Ok(Json(ApiResponse::ok(())))
}

#[derive(serde::Deserialize)]
struct ListPendingStockTransferPlanningsParams {
    store_id: Option<Uuid>,
    source_warehouse_id: Option<Uuid>,
}

async fn list_pending_stock_transfer_plannings(
    State(state): State<AppState>,
    Query(params): Query<ListPendingStockTransferPlanningsParams>,
) -> Result<
    Json<ApiResponse<Vec<crate::domain::stock_transfer_planning::StockTransferPlanning>>>,
    AppError,
> {
    let repo = SqlxStockTransferPlanningRepository::new(state.pool.clone());
    let items = GetPendingStockTransferPlanningsHandler::new(&repo)
        .handle(GetPendingStockTransferPlanningsQuery {
            store_id: params.store_id,
            source_warehouse_id: params.source_warehouse_id,
        })
        .await?;
    Ok(Json(ApiResponse::ok(items)))
}

#[derive(serde::Deserialize)]
struct ApproveStockTransferPlanningRequest {
    plan_ids: Vec<Uuid>,
    driver_name: Option<String>,
    vehicle_number: Option<String>,
    notes: Option<String>,
    user_id: Option<Uuid>,
}

async fn approve_stock_transfer_planning(
    State(state): State<AppState>,
    Json(req): Json<ApproveStockTransferPlanningRequest>,
) -> Result<Json<ApiResponse<Vec<Uuid>>>, AppError> {
    let repo = SqlxStockTransferPlanningRepository::new(state.pool.clone());
    let transfer_repo = SqlxStockTransferRepository::new(state.pool.clone());
    let warehouse_repo = SqlxWarehouseRepository::new(state.pool.clone());
    let number_seq_repo = system::infrastructure::repositories::number_sequence_repository::SqlxNumberSequenceRepository::new();
    let mut uow = UnitOfWork::begin(&state.pool).await?;
    let ids = ApproveStockTransferPlanningHandler::new(
        &repo,
        &transfer_repo,
        &warehouse_repo,
        &number_seq_repo,
    )
    .handle(
        &mut uow,
        ApproveStockTransferPlanningCommand {
            plan_ids: req.plan_ids,
            driver_name: req.driver_name,
            vehicle_number: req.vehicle_number,
            notes: req.notes,
            user_id: req.user_id,
        },
    )
    .await?;
    uow.commit().await?;
    Ok(Json(ApiResponse::ok(ids)))
}

#[derive(serde::Deserialize)]
struct IgnoreStockTransferPlanningRequest {
    id: Uuid,
    user_id: Option<Uuid>,
}

async fn ignore_stock_transfer_planning(
    State(state): State<AppState>,
    Json(req): Json<IgnoreStockTransferPlanningRequest>,
) -> Result<
    Json<ApiResponse<crate::domain::stock_transfer_planning::StockTransferPlanning>>,
    AppError,
> {
    let repo = SqlxStockTransferPlanningRepository::new(state.pool.clone());
    let item = IgnoreStockTransferPlanningHandler::new(&repo)
        .handle(IgnoreStockTransferPlanningCommand {
            id: req.id,
            user_id: req.user_id,
        })
        .await?;
    Ok(Json(ApiResponse::ok(item)))
}

async fn get_stock_transfer_planning(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<
    Json<ApiResponse<crate::domain::stock_transfer_planning::StockTransferPlanning>>,
    AppError,
> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id tidak valid"))?;
    let repo = SqlxStockTransferPlanningRepository::new(state.pool.clone());
    let item = GetStockTransferPlanningHandler::new(&repo)
        .handle(GetStockTransferPlanningQuery { id })
        .await?
        .ok_or_else(|| AppError::not_found("rencana mutasi DC tidak ditemukan"))?;
    Ok(Json(ApiResponse::ok(item)))
}

#[derive(serde::Deserialize)]
struct UpdateStockTransferPlanningRequest {
    transfer_qty: Option<bigdecimal::BigDecimal>,
    is_selected: Option<bool>,
}

async fn update_stock_transfer_planning(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateStockTransferPlanningRequest>,
) -> Result<
    Json<ApiResponse<crate::domain::stock_transfer_planning::StockTransferPlanning>>,
    AppError,
> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id tidak valid"))?;
    let repo = SqlxStockTransferPlanningRepository::new(state.pool.clone());
    let item = UpdateStockTransferPlanningHandler::new(&repo)
        .handle(UpdateStockTransferPlanningCommand {
            id,
            transfer_qty: req.transfer_qty,
            is_selected: req.is_selected,
        })
        .await?;
    Ok(Json(ApiResponse::ok(item)))
}

#[derive(serde::Deserialize)]
struct TransferPlanListParams {
    status: Option<String>,
    product_name: Option<String>,
    start_date: Option<String>,
    end_date: Option<String>,
    limit: Option<u32>,
    offset: Option<u32>,
}

async fn list_stock_transfer_plannings(
    State(state): State<AppState>,
    Query(params): Query<TransferPlanListParams>,
) -> Result<
    Json<ApiResponse<Vec<crate::domain::stock_transfer_planning::StockTransferPlanning>>>,
    AppError,
> {
    let repo = SqlxStockTransferPlanningRepository::new(state.pool.clone());
    let filter = crate::domain::report_filter::DocumentListFilter {
        status: params.status,
        product_name: params.product_name,
        start_date: params.start_date.as_deref().and_then(parse_date_start),
        end_date: params.end_date.as_deref().and_then(parse_date_end),
        limit: params.limit,
        offset: params.offset,
    };
    let (items, total) = GetAllStockTransferPlanningsHandler::new(&repo)
        .handle(GetAllStockTransferPlanningsQuery(filter.clone()))
        .await?;
    let limit = filter.meta_limit(total);
    let page = filter.offset() / limit + 1;
    Ok(Json(ApiResponse::with_meta(
        items,
        shared::response::Meta::new(page, limit, total),
    )))
}

#[derive(serde::Deserialize)]
struct StockValuationParams {
    warehouse_id: Option<Uuid>,
    category_id: Option<Uuid>,
    stock_status: Option<String>,
    limit: Option<u32>,
    offset: Option<u32>,
}

async fn report_stock_valuation(
    State(state): State<AppState>,
    Query(params): Query<StockValuationParams>,
) -> Result<Json<ApiResponse<crate::domain::inventory_report::StockValuationReport>>, AppError> {
    let repo = SqlxInventoryReportRepository::new(state.pool.clone());
    let report = GetStockValuationHandler::new(&repo)
        .handle(GetStockValuationQuery(
            crate::domain::report_filter::StockValuationFilter {
                warehouse_id: params.warehouse_id,
                category_id: params.category_id,
                stock_status: params.stock_status,
                limit: params.limit,
                offset: params.offset,
            },
        ))
        .await?;
    Ok(Json(ApiResponse::ok(report)))
}

#[derive(serde::Deserialize)]
struct StockMovementParams {
    warehouse_id: Uuid,
    product_id: Uuid,
    start_date: Option<String>,
    end_date: Option<String>,
    movement_type: Option<String>,
    document_number: Option<String>,
    limit: Option<u32>,
    offset: Option<u32>,
}

async fn report_stock_movement(
    State(state): State<AppState>,
    Query(params): Query<StockMovementParams>,
) -> Result<Json<ApiResponse<crate::domain::inventory_report::StockMovementReport>>, AppError> {
    let (start_default, end_default) = local_month_range();

    let start = if let Some(s) = &params.start_date {
        parse_date_start(s).unwrap_or(start_default)
    } else {
        start_default
    };
    let end = if let Some(e) = &params.end_date {
        parse_date_end(e).unwrap_or(end_default)
    } else {
        end_default
    };

    let repo = SqlxInventoryReportRepository::new(state.pool.clone());
    let report = GetStockMovementHandler::new(&repo)
        .handle(GetStockMovementQuery(
            crate::domain::report_filter::StockMovementFilter {
                warehouse_id: params.warehouse_id,
                product_id: params.product_id,
                start_date: start,
                end_date: end,
                movement_type: params.movement_type,
                document_number: params.document_number,
                limit: params.limit,
                offset: params.offset,
            },
        ))
        .await?;
    Ok(Json(ApiResponse::ok(report)))
}

#[derive(serde::Deserialize)]
struct LowStockParams {
    warehouse_id: Option<Uuid>,
    category_id: Option<Uuid>,
    supply_source: Option<String>,
    threshold: Option<String>,
}

async fn report_low_stock(
    State(state): State<AppState>,
    Query(params): Query<LowStockParams>,
) -> Result<Json<ApiResponse<Vec<crate::domain::inventory_report::LowStockAlertItem>>>, AppError> {
    let threshold = params
        .threshold
        .as_deref()
        .map(<bigdecimal::BigDecimal as std::str::FromStr>::from_str)
        .transpose()
        .map_err(|_| AppError::validation("threshold tidak valid"))?;
    if let Some(threshold) = &threshold
        && *threshold <= 0
    {
        return Err(AppError::validation("threshold harus lebih dari nol"));
    }
    let repo = SqlxInventoryReportRepository::new(state.pool.clone());
    let items = GetLowStockAlertsHandler::new(&repo)
        .handle(GetLowStockAlertsQuery(
            crate::domain::report_filter::LowStockFilter {
                warehouse_id: params.warehouse_id,
                category_id: params.category_id,
                supply_source: params.supply_source,
                threshold,
            },
        ))
        .await?;
    Ok(Json(ApiResponse::ok(items)))
}

#[derive(serde::Deserialize)]
struct UnfulfilledParams {
    source_warehouse_id: Option<Uuid>,
    destination_warehouse_id: Option<Uuid>,
    store_id: Option<Uuid>,
    product_id: Option<Uuid>,
    status: Option<String>,
    start_date: Option<String>,
    end_date: Option<String>,
    limit: Option<u32>,
    offset: Option<u32>,
}

async fn report_unfulfilled_transfers(
    State(state): State<AppState>,
    Query(params): Query<UnfulfilledParams>,
) -> Result<Json<ApiResponse<crate::domain::inventory_report::UnfulfilledTransferReport>>, AppError>
{
    let (start_default, end_default) = local_month_range();

    let start = if let Some(s) = &params.start_date {
        parse_date_start(s).unwrap_or(start_default)
    } else {
        start_default
    };
    let end = if let Some(e) = &params.end_date {
        parse_date_end(e).unwrap_or(end_default)
    } else {
        end_default
    };

    let repo = SqlxInventoryReportRepository::new(state.pool.clone());
    let report = GetUnfulfilledTransfersHandler::new(&repo)
        .handle(GetUnfulfilledTransfersQuery(
            crate::domain::report_filter::UnfulfilledTransferFilter {
                source_warehouse_id: params.source_warehouse_id,
                destination_warehouse_id: params.destination_warehouse_id,
                store_id: params.store_id,
                product_id: params.product_id,
                status: params.status,
                start_date: start,
                end_date: end,
                limit: params.limit,
                offset: params.offset,
            },
        ))
        .await?;
    Ok(Json(ApiResponse::ok(report)))
}

#[derive(serde::Deserialize)]
struct DeadStockParams {
    warehouse_id: Option<Uuid>,
    category_id: Option<Uuid>,
    product_id: Option<Uuid>,
    inactive_days: Option<i64>,
    classification: Option<String>,
    limit: Option<u32>,
    offset: Option<u32>,
}

async fn report_dead_stock(
    State(state): State<AppState>,
    Query(params): Query<DeadStockParams>,
) -> Result<Json<ApiResponse<crate::domain::inventory_report::DeadStockReport>>, AppError> {
    let repo = SqlxInventoryReportRepository::new(state.pool.clone());
    let report = GetDeadStockReportHandler::new(&repo)
        .handle(GetDeadStockReportQuery(
            crate::domain::report_filter::DeadStockFilter {
                warehouse_id: params.warehouse_id,
                category_id: params.category_id,
                product_id: params.product_id,
                inactive_days: params.inactive_days.unwrap_or(30),
                classification: params.classification.unwrap_or_else(|| "ALL".to_string()),
                limit: params.limit,
                offset: params.offset,
            },
        ))
        .await?;
    Ok(Json(ApiResponse::ok(report)))
}

/// Awal dan akhir bulan berjalan menurut zona waktu aplikasi (waktu lokal).
fn local_month_range() -> (jiff::Timestamp, jiff::Timestamp) {
    let tz = jiff::tz::TimeZone::system();
    let now = jiff::Timestamp::now().to_zoned_datetime(tz.clone());
    let year = now.year();
    let month = now.month();
    let start_date = jiff::civil::Date::new(year, month, 1).expect("awal bulan valid");
    let (next_year, next_month) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let next_date = jiff::civil::Date::new(next_year, next_month, 1).expect("awal bulan valid");
    let start = start_date
        .at(0, 0, 0, 0)
        .to_zoned_datetime(tz.clone())
        .expect("awal bulan valid")
        .timestamp();
    let next_start = next_date
        .at(0, 0, 0, 0)
        .to_zoned_datetime(tz)
        .expect("awal bulan valid")
        .timestamp();
    let end = jiff::Timestamp::from_second(next_start.as_second() - 1).unwrap_or(now.timestamp());
    (start, end)
}

fn parse_date_start(s: &str) -> Option<jiff::Timestamp> {
    let date: jiff::civil::Date = s.parse().ok()?;
    Some(
        date.at(0, 0, 0, 0)
            .to_zoned_datetime(jiff::tz::TimeZone::system())
            .ok()?
            .timestamp(),
    )
}

fn parse_date_end(s: &str) -> Option<jiff::Timestamp> {
    let ts = parse_date_start(s)?;
    jiff::Timestamp::from_second(ts.as_second() + 86399).ok()
}
