//! Handler HTTP dan router resource `customers`, `pos-registers`, dan
//! `pos-sessions`.
//!
//! Handler hanya: ekstrak input → panggil command/query → bentuk response.
//! Tidak ada SQL di sini (`rules.md` 11.1).

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{delete, get, post},
};
use bigdecimal::BigDecimal;
use serde::Deserialize;
use shared::{error::AppError, response::ApiResponse, state::AppState, uow::UnitOfWork};
use std::str::FromStr;
use uuid::Uuid;

use crate::{
    cqrs::{
        commands::{
            close_pos_session::{ClosePosSessionCommand, ClosePosSessionHandler},
            create_customer::{CreateCustomerCommand, CreateCustomerHandler},
            create_point_exclusion::{CreatePointExclusionCommand, CreatePointExclusionHandler},
            create_pos_invoice::{
                CreatePosInvoiceCommand, CreatePosInvoiceHandler, PosInvoiceLineInput,
            },
            create_pos_register::{CreatePosRegisterCommand, CreatePosRegisterHandler},
            create_pos_return::{
                CreatePosReturnCommand, CreatePosReturnHandler, PosReturnLineInput,
            },
            create_promotion::{CreatePromotionCommand, CreatePromotionHandler},
            create_promotion_condition::{
                CreatePromotionConditionCommand, CreatePromotionConditionHandler,
            },
            create_promotion_reward::{CreatePromotionRewardCommand, CreatePromotionRewardHandler},
            create_promotion_target_item::{
                CreatePromotionTargetItemCommand, CreatePromotionTargetItemHandler,
                DeletePromotionTargetItemCommand, DeletePromotionTargetItemHandler,
            },
            create_promotion_usage_log::{
                CreatePromotionUsageLogCommand, CreatePromotionUsageLogHandler,
            },
            create_sales_item_promotion::{
                CreateSalesItemPromotionCommand, CreateSalesItemPromotionHandler,
            },
            deactivate_customer::{DeactivateCustomerCommand, DeactivateCustomerHandler},
            deactivate_pos_register::{DeactivatePosRegisterCommand, DeactivatePosRegisterHandler},
            deactivate_promotion::{DeactivatePromotionCommand, DeactivatePromotionHandler},
            delete_point_exclusion::{DeletePointExclusionCommand, DeletePointExclusionHandler},
            delete_promotion_condition::{
                DeletePromotionConditionCommand, DeletePromotionConditionHandler,
            },
            delete_promotion_reward::{DeletePromotionRewardCommand, DeletePromotionRewardHandler},
            open_pos_session::{OpenPosSessionCommand, OpenPosSessionHandler},
            update_customer::{UpdateCustomerCommand, UpdateCustomerHandler},
            update_pos_register::{UpdatePosRegisterCommand, UpdatePosRegisterHandler},
            update_promotion::{UpdatePromotionCommand, UpdatePromotionHandler},
            update_promotion_condition::{
                UpdatePromotionConditionCommand, UpdatePromotionConditionHandler,
            },
            update_promotion_reward::{UpdatePromotionRewardCommand, UpdatePromotionRewardHandler},
            void_pos_invoice::{VoidPosInvoiceCommand, VoidPosInvoiceHandler},
        },
        queries::{
            get_customer::{GetCustomerHandler, GetCustomerQuery},
            get_pos_invoice::{GetPosInvoiceHandler, GetPosInvoiceQuery},
            get_pos_register::{GetPosRegisterHandler, GetPosRegisterQuery},
            get_pos_return::{GetPosReturnHandler, GetPosReturnQuery},
            get_pos_session::{GetPosSessionHandler, GetPosSessionQuery},
            get_promotion::{GetPromotionHandler, GetPromotionQuery},
            get_promotion_condition::{GetPromotionConditionHandler, GetPromotionConditionQuery},
            get_promotion_reward::{GetPromotionRewardHandler, GetPromotionRewardQuery},
            list_customers::{
                DEFAULT_LIMIT as CUSTOMER_DEFAULT_LIMIT, ListCustomersHandler, ListCustomersQuery,
            },
            list_point_exclusions::{
                DEFAULT_LIMIT as POINT_EXCLUSION_DEFAULT_LIMIT, ListPointExclusionsHandler,
                ListPointExclusionsQuery,
            },
            list_pos_invoices::{
                DEFAULT_LIMIT as POS_INVOICE_DEFAULT_LIMIT, ListPosInvoicesHandler,
                ListPosInvoicesQuery,
            },
            list_pos_registers::{
                DEFAULT_LIMIT as POS_REGISTER_DEFAULT_LIMIT, ListPosRegistersHandler,
                ListPosRegistersQuery,
            },
            list_pos_returns::{
                DEFAULT_LIMIT as POS_RETURN_DEFAULT_LIMIT, ListPosReturnsHandler,
                ListPosReturnsQuery,
            },
            list_pos_sessions::{
                DEFAULT_LIMIT as POS_SESSION_DEFAULT_LIMIT, ListPosSessionsHandler,
                ListPosSessionsQuery,
            },
            list_promotion_conditions::{
                ListPromotionConditionsHandler, ListPromotionConditionsQuery,
            },
            list_promotion_rewards::{ListPromotionRewardsHandler, ListPromotionRewardsQuery},
            list_promotion_target_items::{
                ListPromotionTargetItemsHandler, ListPromotionTargetItemsQuery,
            },
            list_promotion_usage_logs::{
                ListPromotionUsageLogsHandler, ListPromotionUsageLogsQuery,
            },
            list_promotions::{
                DEFAULT_LIMIT as PROMOTION_DEFAULT_LIMIT, ListPromotionsHandler,
                ListPromotionsQuery,
            },
            list_sales_item_promotions::{
                ListSalesItemPromotionsHandler, ListSalesItemPromotionsQuery,
            },
            pos_session_x_report::{GetPosSessionXReportHandler, GetPosSessionXReportQuery},
            pos_session_z_report::{GetPosSessionZReportHandler, GetPosSessionZReportQuery},
            sales_report_summary::{GetSalesSummaryHandler, SalesSummaryQuery},
        },
    },
    domain::pos_register::PosRegisterStatus,
    infrastructure::repositories::{
        SqlxCustomerRepository, SqlxPointExclusionRepository, SqlxPosInvoiceRepository,
        SqlxPosRegisterRepository, SqlxPosReturnRepository, SqlxPosSessionRepository,
        SqlxProductCatalogReader, SqlxPromotionConditionRepository, SqlxPromotionRepository,
        SqlxPromotionRewardRepository, SqlxPromotionTargetItemRepository,
        SqlxPromotionUsageLogRepository, SqlxSalesItemPromotionRepository,
        SqlxSalesReportRepository,
    },
    ports::pos_return_repository::PosReturnRepository,
    presentation::dto::{
        ClosePosSessionRequest, CreateCustomerRequest, CreatePointExclusionRequest,
        CreatePosInvoiceRequest, CreatePosRegisterRequest, CreatePosReturnRequest,
        CreatePromotionConditionRequest, CreatePromotionRequest, CreatePromotionRewardRequest,
        CreatePromotionTargetItemRequest, CreatePromotionUsageLogRequest,
        CreateSalesItemPromotionRequest, CustomerResponse, OpenPosSessionRequest,
        PointExclusionResponse, PosInvoiceResponse, PosRegisterResponse, PosReturnResponse,
        PosSessionResponse, PromotionConditionResponse, PromotionResponse, PromotionRewardResponse,
        PromotionTargetItemResponse, PromotionUsageLogResponse, SalesItemPromotionResponse,
        UpdateCustomerRequest, UpdatePosRegisterRequest, UpdatePromotionRequest,
    },
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/sales/customers",
            get(list_customers).post(create_customer),
        )
        .route(
            "/api/v1/sales/customers/{id}",
            get(get_customer)
                .put(update_customer)
                .delete(deactivate_customer),
        )
        .route(
            "/api/v1/sales/point-exclusions",
            get(list_point_exclusions).post(create_point_exclusion),
        )
        .route(
            "/api/v1/sales/point-exclusions/{id}",
            delete(delete_point_exclusion),
        )
        .route(
            "/api/v1/sales/pos-registers",
            get(list_pos_registers).post(create_pos_register),
        )
        .route(
            "/api/v1/sales/pos-registers/{id}",
            get(get_pos_register)
                .put(update_pos_register)
                .delete(deactivate_pos_register),
        )
        .route(
            "/api/v1/sales/pos-sessions",
            get(list_pos_sessions).post(open_pos_session),
        )
        .route("/api/v1/sales/pos-sessions/{id}", get(get_pos_session))
        .route(
            "/api/v1/sales/pos-sessions/{id}/close",
            post(close_pos_session),
        )
        .route(
            "/api/v1/sales/pos-sessions/{id}/z-report",
            get(get_pos_session_z_report),
        )
        .route(
            "/api/v1/sales/pos-sessions/{id}/x-report",
            get(get_pos_session_x_report),
        )
        .route(
            "/api/v1/sales/pos-invoices",
            get(list_pos_invoices).post(create_pos_invoice),
        )
        .route("/api/v1/sales/pos-invoices/{id}", get(get_pos_invoice))
        .route(
            "/api/v1/sales/pos-invoices/{id}/void",
            post(void_pos_invoice),
        )
        .route(
            "/api/v1/sales/pos-returns",
            get(list_pos_returns).post(create_pos_return),
        )
        .route("/api/v1/sales/pos-returns/{id}", get(get_pos_return))
        .route(
            "/api/v1/sales/promotions",
            get(list_promotions).post(create_promotion),
        )
        .route(
            "/api/v1/sales/promotions/{id}",
            get(get_promotion)
                .put(update_promotion)
                .delete(deactivate_promotion),
        )
        .route(
            "/api/v1/sales/promotion-conditions",
            get(list_promotion_conditions).post(create_promotion_condition),
        )
        .route(
            "/api/v1/sales/promotion-conditions/{id}",
            get(get_promotion_condition)
                .put(update_promotion_condition)
                .delete(delete_promotion_condition),
        )
        .route(
            "/api/v1/sales/promotion-rewards",
            get(list_promotion_rewards).post(create_promotion_reward),
        )
        .route(
            "/api/v1/sales/promotion-rewards/{id}",
            get(get_promotion_reward)
                .put(update_promotion_reward)
                .delete(delete_promotion_reward),
        )
        .route(
            "/api/v1/sales/promotion-target-items",
            get(list_promotion_target_items).post(create_promotion_target_item),
        )
        .route(
            "/api/v1/sales/promotion-target-items/{id}",
            delete(delete_promotion_target_item),
        )
        .route(
            "/api/v1/sales/promotion-usage-logs",
            get(list_promotion_usage_logs).post(create_promotion_usage_log),
        )
        .route(
            "/api/v1/sales/sales-item-promotions",
            get(list_sales_item_promotions).post(create_sales_item_promotion),
        )
        .route("/api/v1/sales/reports/summary", get(sales_report_summary))
}

async fn create_customer(
    State(state): State<AppState>,
    Json(req): Json<CreateCustomerRequest>,
) -> Result<(StatusCode, Json<ApiResponse<CustomerResponse>>), AppError> {
    let repo = SqlxCustomerRepository::new(state.pool.clone());
    let customer = CreateCustomerHandler::new(&repo)
        .handle(CreateCustomerCommand {
            code: req.code,
            name: req.name,
            email: req.email,
            phone: req.phone,
            address: req.address,
            tax_id: req.tax_id,
        })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(CustomerResponse::from(&customer))),
    ))
}

async fn get_customer(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<CustomerResponse>>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id customer tidak valid"))?;
    let repo = SqlxCustomerRepository::new(state.pool.clone());
    let customer = GetCustomerHandler::new(&repo)
        .handle(GetCustomerQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(CustomerResponse::from(&customer))))
}

async fn list_customers(
    State(state): State<AppState>,
    Query(params): Query<ListCustomersParams>,
) -> Result<Json<ApiResponse<Vec<CustomerResponse>>>, AppError> {
    let repo = SqlxCustomerRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(CUSTOMER_DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);
    let customers = ListCustomersHandler::new(&repo)
        .handle(ListCustomersQuery {
            search: params.search,
            limit,
            offset,
        })
        .await?;
    let data: Vec<CustomerResponse> = customers.iter().map(CustomerResponse::from).collect();

    Ok(Json(ApiResponse::ok(data)))
}

async fn update_customer(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateCustomerRequest>,
) -> Result<Json<ApiResponse<CustomerResponse>>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id customer tidak valid"))?;
    let repo = SqlxCustomerRepository::new(state.pool.clone());
    let customer = UpdateCustomerHandler::new(&repo)
        .handle(UpdateCustomerCommand {
            id,
            code: req.code,
            name: req.name,
            email: req.email,
            phone: req.phone,
            address: req.address,
            tax_id: req.tax_id,
            is_active: req.is_active,
        })
        .await?;

    Ok(Json(ApiResponse::ok(CustomerResponse::from(&customer))))
}

async fn deactivate_customer(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id customer tidak valid"))?;
    let repo = SqlxCustomerRepository::new(state.pool.clone());
    DeactivateCustomerHandler::new(&repo)
        .handle(DeactivateCustomerCommand { id })
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct ListCustomersParams {
    pub search: Option<String>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

async fn create_pos_register(
    State(state): State<AppState>,
    Json(req): Json<CreatePosRegisterRequest>,
) -> Result<(StatusCode, Json<ApiResponse<PosRegisterResponse>>), AppError> {
    let repo = SqlxPosRegisterRepository::new(state.pool.clone());
    let starting_cash = match req.starting_cash.as_deref() {
        Some(value) => parse_money(value)?,
        None => BigDecimal::from(0),
    };
    let warehouse_id = match req.warehouse_id {
        Some(id) => id,
        None => {
            sqlx::query_scalar::<_, String>("SELECT id FROM warehouses ORDER BY created_at LIMIT 1")
                .fetch_optional(&state.pool)
                .await?
                .map(|v| Uuid::parse_str(&v).unwrap_or(Uuid::nil()))
                .unwrap_or(Uuid::nil())
        }
    };
    let register = CreatePosRegisterHandler::new(&repo)
        .handle(CreatePosRegisterCommand {
            name: req.name,
            code: req.code,
            starting_cash,
            warehouse_id,
            store_id: req.store_id,
        })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(PosRegisterResponse::from(&register))),
    ))
}

async fn get_pos_register(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<PosRegisterResponse>>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id register tidak valid"))?;
    let repo = SqlxPosRegisterRepository::new(state.pool.clone());
    let register = GetPosRegisterHandler::new(&repo)
        .handle(GetPosRegisterQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(PosRegisterResponse::from(&register))))
}

async fn list_pos_registers(
    State(state): State<AppState>,
    Query(params): Query<ListPosRegistersParams>,
) -> Result<Json<ApiResponse<Vec<PosRegisterResponse>>>, AppError> {
    let repo = SqlxPosRegisterRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(POS_REGISTER_DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);
    let registers = ListPosRegistersHandler::new(&repo)
        .handle(ListPosRegistersQuery { limit, offset })
        .await?;
    let data: Vec<PosRegisterResponse> = registers.iter().map(PosRegisterResponse::from).collect();

    Ok(Json(ApiResponse::ok(data)))
}

async fn update_pos_register(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdatePosRegisterRequest>,
) -> Result<Json<ApiResponse<PosRegisterResponse>>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id register tidak valid"))?;
    let status = PosRegisterStatus::parse(&req.status)
        .map_err(|err| AppError::validation(err.to_string()))?;
    let repo = SqlxPosRegisterRepository::new(state.pool.clone());
    let register = UpdatePosRegisterHandler::new(&repo)
        .handle(UpdatePosRegisterCommand {
            id,
            name: req.name,
            code: req.code,
            starting_cash: parse_money(&req.starting_cash)?,
            status,
        })
        .await?;

    Ok(Json(ApiResponse::ok(PosRegisterResponse::from(&register))))
}

async fn deactivate_pos_register(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id register tidak valid"))?;
    let repo = SqlxPosRegisterRepository::new(state.pool.clone());
    DeactivatePosRegisterHandler::new(&repo)
        .handle(DeactivatePosRegisterCommand { id })
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct ListPosRegistersParams {
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

async fn open_pos_session(
    State(state): State<AppState>,
    Json(req): Json<OpenPosSessionRequest>,
) -> Result<(StatusCode, Json<ApiResponse<PosSessionResponse>>), AppError> {
    let start_cash = match req.start_cash.as_deref() {
        Some(value) => parse_money(value)?,
        None => BigDecimal::from(0),
    };
    let session_repo = SqlxPosSessionRepository::new(state.pool.clone());
    let register_repo = SqlxPosRegisterRepository::new(state.pool.clone());
    let mut uow = UnitOfWork::begin(&state.pool).await?;
    let session = OpenPosSessionHandler::new(&session_repo, &register_repo)
        .handle(
            &mut uow,
            OpenPosSessionCommand {
                pos_register_id: req.pos_register_id,
                user_id: req.user_id,
                start_cash,
            },
        )
        .await?;
    uow.commit().await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(PosSessionResponse::from(&session))),
    ))
}

async fn get_pos_session(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<PosSessionResponse>>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id sesi tidak valid"))?;
    let repo = SqlxPosSessionRepository::new(state.pool.clone());
    let session = GetPosSessionHandler::new(&repo)
        .handle(GetPosSessionQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(PosSessionResponse::from(&session))))
}

async fn close_pos_session(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<ClosePosSessionRequest>,
) -> Result<Json<ApiResponse<PosSessionResponse>>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id sesi tidak valid"))?;
    let actual_cash = parse_money(&req.actual_cash)?;
    let repo = SqlxPosSessionRepository::new(state.pool.clone());
    let mut uow = UnitOfWork::begin(&state.pool).await?;
    let session = ClosePosSessionHandler::new(&repo)
        .handle(&mut uow, ClosePosSessionCommand { id, actual_cash })
        .await?;
    uow.commit().await?;

    Ok(Json(ApiResponse::ok(PosSessionResponse::from(&session))))
}

async fn list_pos_sessions(
    State(state): State<AppState>,
    Query(params): Query<ListPosSessionsParams>,
) -> Result<Json<ApiResponse<Vec<PosSessionResponse>>>, AppError> {
    let repo = SqlxPosSessionRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(POS_SESSION_DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);
    let sessions = ListPosSessionsHandler::new(&repo)
        .handle(ListPosSessionsQuery { limit, offset })
        .await?;
    let data: Vec<PosSessionResponse> = sessions.iter().map(PosSessionResponse::from).collect();

    Ok(Json(ApiResponse::ok(data)))
}

async fn create_pos_invoice(
    State(state): State<AppState>,
    Json(req): Json<CreatePosInvoiceRequest>,
) -> Result<(StatusCode, Json<ApiResponse<PosInvoiceResponse>>), AppError> {
    let discount_amount = match req.discount_amount.as_deref() {
        Some(value) => parse_money(value)?,
        None => BigDecimal::from(0),
    };
    let tax_amount = match req.tax_amount.as_deref() {
        Some(value) => parse_money(value)?,
        None => BigDecimal::from(0),
    };
    let items = req
        .items
        .into_iter()
        .map(|item| PosInvoiceLineInput {
            product_id: item.product_id,
            quantity: item.quantity,
        })
        .collect();

    let session_repo = SqlxPosSessionRepository::new(state.pool.clone());
    let invoice_repo = SqlxPosInvoiceRepository::new(state.pool.clone());
    let price_reader = SqlxProductCatalogReader::new();
    let inventory_repo = inventory::infrastructure::repositories::SqlxInventoryStockRepository::new(
        state.pool.clone(),
    );
    let journal_repo = finance::infrastructure::repositories::journal_posting_repository::SqlxJournalPostingRepository::new();
    let promotion_repo = SqlxPromotionRepository::new(state.pool.clone());
    let condition_repo = SqlxPromotionConditionRepository::new(state.pool.clone());
    let reward_repo = SqlxPromotionRewardRepository::new(state.pool.clone());
    let target_item_repo = SqlxPromotionTargetItemRepository::new(state.pool.clone());
    let usage_log_repo = SqlxPromotionUsageLogRepository::new(state.pool.clone());
    let sales_item_promo_repo = SqlxSalesItemPromotionRepository::new(state.pool.clone());

    let mut uow = UnitOfWork::begin(&state.pool).await?;
    let (invoice, lines) = CreatePosInvoiceHandler::new(
        &session_repo,
        &invoice_repo,
        &price_reader,
        &inventory_repo,
        &journal_repo,
        &promotion_repo,
        &condition_repo,
        &reward_repo,
        &target_item_repo,
        &usage_log_repo,
        &sales_item_promo_repo,
    )
    .handle(
        &mut uow,
        CreatePosInvoiceCommand {
            pos_session_id: req.pos_session_id,
            customer_id: req.customer_id,
            server_user_id: req.server_user_id,
            payment_method: req.payment_method,
            discount_amount,
            tax_amount,
            items,
        },
    )
    .await?;
    uow.commit().await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(PosInvoiceResponse::from_parts(
            &invoice,
            &lines,
            &[],
        ))),
    ))
}

async fn get_pos_invoice(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<PosInvoiceResponse>>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id invoice tidak valid"))?;

    let invoice_repo = SqlxPosInvoiceRepository::new(state.pool.clone());
    let return_repo = SqlxPosReturnRepository::new(state.pool.clone());
    let (invoice, items) = GetPosInvoiceHandler::new(&invoice_repo)
        .handle(GetPosInvoiceQuery { id })
        .await?;
    let returns = return_repo.list_by_invoice(id).await?;
    let return_responses: Vec<PosReturnResponse> = returns
        .iter()
        .map(|(pos_return, items)| PosReturnResponse::from_parts(pos_return, items))
        .collect();

    Ok(Json(ApiResponse::ok(PosInvoiceResponse::from_parts(
        &invoice,
        &items,
        &return_responses,
    ))))
}

async fn list_pos_invoices(
    State(state): State<AppState>,
    Query(params): Query<ListPosInvoicesParams>,
) -> Result<Json<ApiResponse<Vec<PosInvoiceResponse>>>, AppError> {
    let repo = SqlxPosInvoiceRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(POS_INVOICE_DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);
    let invoices = ListPosInvoicesHandler::new(&repo)
        .handle(ListPosInvoicesQuery { limit, offset })
        .await?;
    let data: Vec<PosInvoiceResponse> = invoices
        .iter()
        .map(|invoice| PosInvoiceResponse::from_parts(invoice, &[], &[]))
        .collect();

    Ok(Json(ApiResponse::ok(data)))
}

async fn create_pos_return(
    State(state): State<AppState>,
    Json(req): Json<CreatePosReturnRequest>,
) -> Result<(StatusCode, Json<ApiResponse<PosReturnResponse>>), AppError> {
    let items = req
        .items
        .into_iter()
        .map(|item| PosReturnLineInput {
            product_id: item.product_id,
            quantity: item.quantity,
        })
        .collect();

    let invoice_repo = SqlxPosInvoiceRepository::new(state.pool.clone());
    let return_repo = SqlxPosReturnRepository::new(state.pool.clone());
    let session_repo = SqlxPosSessionRepository::new(state.pool.clone());
    let inventory_repo = inventory::infrastructure::repositories::SqlxInventoryStockRepository::new(
        state.pool.clone(),
    );
    let journal_repo = finance::infrastructure::repositories::journal_posting_repository::SqlxJournalPostingRepository::new();

    let mut uow = UnitOfWork::begin(&state.pool).await?;
    let (pos_return, lines) = CreatePosReturnHandler::new(
        &invoice_repo,
        &return_repo,
        &session_repo,
        &inventory_repo,
        &journal_repo,
    )
    .handle(
        &mut uow,
        CreatePosReturnCommand {
            pos_invoice_id: req.pos_invoice_id,
            reason: req.reason,
            items,
        },
    )
    .await?;
    uow.commit().await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(PosReturnResponse::from_parts(
            &pos_return,
            &lines,
        ))),
    ))
}

async fn get_pos_return(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<PosReturnResponse>>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id retur tidak valid"))?;
    let repo = SqlxPosReturnRepository::new(state.pool.clone());
    let (pos_return, items) = GetPosReturnHandler::new(&repo)
        .handle(GetPosReturnQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(PosReturnResponse::from_parts(
        &pos_return,
        &items,
    ))))
}

async fn list_pos_returns(
    State(state): State<AppState>,
    Query(params): Query<ListPosReturnsParams>,
) -> Result<Json<ApiResponse<Vec<PosReturnResponse>>>, AppError> {
    let repo = SqlxPosReturnRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(POS_RETURN_DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);
    let returns = ListPosReturnsHandler::new(&repo)
        .handle(ListPosReturnsQuery { limit, offset })
        .await?;
    let data: Vec<PosReturnResponse> = returns
        .iter()
        .map(|pos_return| PosReturnResponse::from_parts(pos_return, &[]))
        .collect();

    Ok(Json(ApiResponse::ok(data)))
}

#[derive(Deserialize)]
pub struct ListPosReturnsParams {
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Deserialize)]
pub struct ListPosInvoicesParams {
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Deserialize)]
pub struct ListPosSessionsParams {
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

async fn get_pos_session_z_report(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<crate::domain::pos_report::PosSessionZReport>>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id sesi tidak valid"))?;
    let session_repo = SqlxPosSessionRepository::new(state.pool.clone());
    let invoice_repo = SqlxPosInvoiceRepository::new(state.pool.clone());
    let return_repo = SqlxPosReturnRepository::new(state.pool.clone());
    let register_repo = SqlxPosRegisterRepository::new(state.pool.clone());
    let report = GetPosSessionZReportHandler::new(
        &session_repo,
        &invoice_repo,
        &return_repo,
        &register_repo,
    )
    .handle(GetPosSessionZReportQuery { session_id: id })
    .await?;
    Ok(Json(ApiResponse::ok(report)))
}

#[derive(Deserialize)]
struct SalesReportSummaryParams {
    start_date: jiff::civil::Date,
    end_date: jiff::civil::Date,
}

async fn sales_report_summary(
    State(state): State<AppState>,
    Query(params): Query<SalesReportSummaryParams>,
) -> Result<Json<ApiResponse<crate::domain::sales_report::SalesSummaryReport>>, AppError> {
    let repo = SqlxSalesReportRepository::new(state.pool.clone());
    let report = GetSalesSummaryHandler::new(&repo)
        .handle(SalesSummaryQuery {
            start_date: params.start_date,
            end_date: params.end_date,
        })
        .await?;
    Ok(Json(ApiResponse::ok(report)))
}

fn parse_money(value: &str) -> Result<BigDecimal, AppError> {
    value
        .trim()
        .parse::<BigDecimal>()
        .map_err(|_| AppError::validation("nominal bukan angka desimal valid"))
}

async fn create_promotion(
    State(state): State<AppState>,
    Json(req): Json<CreatePromotionRequest>,
) -> Result<(StatusCode, Json<ApiResponse<PromotionResponse>>), AppError> {
    let value = BigDecimal::from_str(&req.value)
        .map_err(|_| AppError::validation("nilai promo tidak valid"))?;
    let repo = SqlxPromotionRepository::new(state.pool.clone());
    let mut uow = UnitOfWork::begin(&state.pool).await?;
    let promotion = CreatePromotionHandler::new(&repo)
        .handle(
            &mut uow,
            CreatePromotionCommand {
                code: req.code,
                name: req.name,
                description: req.description,
                promotion_type: req.promotion_type,
                value,
                start_date: req.start_date,
                end_date: req.end_date,
                is_active: req.is_active.unwrap_or(true),
                usage_limit: req.usage_limit,
                priority: req.priority.unwrap_or(0),
                is_stackable: req.is_stackable.unwrap_or(false),
                apply_multiple: req.apply_multiple.unwrap_or(false),
                max_applications: req.max_applications,
                limit_per_customer: req.limit_per_customer,
                limit_reset_period: req.limit_reset_period,
                sponsor_supplier_id: req.sponsor_supplier_id,
                supplier_funding_pct: req.supplier_funding_pct,
                store_id: req.store_id,
                product_ids: req.product_ids.unwrap_or_default(),
            },
        )
        .await?;
    uow.commit().await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(PromotionResponse::from(&promotion))),
    ))
}

async fn get_promotion(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<PromotionResponse>>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id promo tidak valid"))?;
    let repo = SqlxPromotionRepository::new(state.pool.clone());
    let promotion = GetPromotionHandler::new(&repo)
        .handle(GetPromotionQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(PromotionResponse::from(&promotion))))
}

async fn list_promotions(
    State(state): State<AppState>,
    Query(params): Query<ListPromotionsParams>,
) -> Result<Json<ApiResponse<Vec<PromotionResponse>>>, AppError> {
    let repo = SqlxPromotionRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(PROMOTION_DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);
    let promotions = ListPromotionsHandler::new(&repo)
        .handle(ListPromotionsQuery {
            search: params.search,
            limit,
            offset,
        })
        .await?;
    let data: Vec<PromotionResponse> = promotions.iter().map(PromotionResponse::from).collect();

    Ok(Json(ApiResponse::ok(data)))
}

async fn update_promotion(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdatePromotionRequest>,
) -> Result<Json<ApiResponse<PromotionResponse>>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id promo tidak valid"))?;
    let value = BigDecimal::from_str(&req.value)
        .map_err(|_| AppError::validation("nilai promo tidak valid"))?;
    let repo = SqlxPromotionRepository::new(state.pool.clone());
    let mut uow = UnitOfWork::begin(&state.pool).await?;

    let promotion = UpdatePromotionHandler::new(&repo)
        .handle(
            &mut uow,
            UpdatePromotionCommand {
                id,
                code: req.code,
                name: req.name,
                description: req.description,
                promotion_type: req.promotion_type,
                value,
                start_date: req.start_date,
                end_date: req.end_date,
                is_active: req.is_active,
                usage_limit: req.usage_limit,
                times_used: req.times_used,
                priority: req.priority.unwrap_or(0),
                is_stackable: req.is_stackable.unwrap_or(false),
                apply_multiple: req.apply_multiple.unwrap_or(false),
                max_applications: req.max_applications,
                limit_per_customer: req.limit_per_customer,
                limit_reset_period: req.limit_reset_period,
                sponsor_supplier_id: req.sponsor_supplier_id,
                supplier_funding_pct: req.supplier_funding_pct,
                store_id: req.store_id,
                product_ids: req.product_ids.unwrap_or_default(),
            },
        )
        .await?;

    uow.commit().await?;

    Ok(Json(ApiResponse::ok(PromotionResponse::from(&promotion))))
}

async fn deactivate_promotion(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id promo tidak valid"))?;
    let repo = SqlxPromotionRepository::new(state.pool.clone());
    DeactivatePromotionHandler::new(&repo)
        .handle(DeactivatePromotionCommand { id })
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct ListPromotionsParams {
    pub search: Option<String>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Deserialize)]
struct PromotionIdQuery {
    promotion_id: Uuid,
}

async fn create_promotion_condition(
    State(state): State<AppState>,
    Json(req): Json<CreatePromotionConditionRequest>,
) -> Result<(StatusCode, Json<ApiResponse<PromotionConditionResponse>>), AppError> {
    let required_value = BigDecimal::from_str(&req.required_value)
        .map_err(|_| AppError::validation("nilai syarat promo tidak valid"))?;
    let repo = SqlxPromotionConditionRepository::new(state.pool.clone());
    let condition = CreatePromotionConditionHandler::new(&repo)
        .handle(CreatePromotionConditionCommand {
            promotion_id: req.promotion_id,
            condition_type: req.condition_type,
            target_type: req.target_type,
            target_id: req.target_id,
            required_value,
        })
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(PromotionConditionResponse::from(
            &condition,
        ))),
    ))
}

async fn get_promotion_condition(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<PromotionConditionResponse>>, AppError> {
    let repo = SqlxPromotionConditionRepository::new(state.pool.clone());
    let condition = GetPromotionConditionHandler::new(&repo)
        .handle(GetPromotionConditionQuery { id })
        .await?;
    Ok(Json(ApiResponse::ok(PromotionConditionResponse::from(
        &condition,
    ))))
}

async fn list_promotion_conditions(
    State(state): State<AppState>,
    Query(q): Query<PromotionIdQuery>,
) -> Result<Json<ApiResponse<Vec<PromotionConditionResponse>>>, AppError> {
    let repo = SqlxPromotionConditionRepository::new(state.pool.clone());
    let items = ListPromotionConditionsHandler::new(&repo)
        .handle(ListPromotionConditionsQuery {
            promotion_id: q.promotion_id,
        })
        .await?;
    let data = items.iter().map(PromotionConditionResponse::from).collect();
    Ok(Json(ApiResponse::ok(data)))
}

async fn update_promotion_condition(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<CreatePromotionConditionRequest>,
) -> Result<Json<ApiResponse<PromotionConditionResponse>>, AppError> {
    let required_value = BigDecimal::from_str(&req.required_value)
        .map_err(|_| AppError::validation("nilai syarat promo tidak valid"))?;
    let repo = SqlxPromotionConditionRepository::new(state.pool.clone());
    let condition = UpdatePromotionConditionHandler::new(&repo)
        .handle(UpdatePromotionConditionCommand {
            id,
            condition_type: req.condition_type,
            target_type: req.target_type,
            target_id: req.target_id,
            required_value,
        })
        .await?;
    Ok(Json(ApiResponse::ok(PromotionConditionResponse::from(
        &condition,
    ))))
}

async fn delete_promotion_condition(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let repo = SqlxPromotionConditionRepository::new(state.pool.clone());
    DeletePromotionConditionHandler::new(&repo)
        .handle(DeletePromotionConditionCommand { id })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn create_promotion_reward(
    State(state): State<AppState>,
    Json(req): Json<CreatePromotionRewardRequest>,
) -> Result<(StatusCode, Json<ApiResponse<PromotionRewardResponse>>), AppError> {
    let reward_value = BigDecimal::from_str(&req.reward_value)
        .map_err(|_| AppError::validation("nilai hadiah promo tidak valid"))?;
    let max_discount_amount = req
        .max_discount_amount
        .as_deref()
        .map(BigDecimal::from_str)
        .transpose()
        .map_err(|_| AppError::validation("batas diskon maksimum tidak valid"))?;
    let repo = SqlxPromotionRewardRepository::new(state.pool.clone());
    let reward = CreatePromotionRewardHandler::new(&repo)
        .handle(CreatePromotionRewardCommand {
            promotion_id: req.promotion_id,
            reward_type: req.reward_type,
            target_type: req.target_type,
            target_id: req.target_id,
            reward_value,
            max_discount_amount,
            limit_per_customer: req.limit_per_customer,
        })
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(PromotionRewardResponse::from(&reward))),
    ))
}

async fn get_promotion_reward(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<PromotionRewardResponse>>, AppError> {
    let repo = SqlxPromotionRewardRepository::new(state.pool.clone());
    let reward = GetPromotionRewardHandler::new(&repo)
        .handle(GetPromotionRewardQuery { id })
        .await?;
    Ok(Json(ApiResponse::ok(PromotionRewardResponse::from(
        &reward,
    ))))
}

async fn list_promotion_rewards(
    State(state): State<AppState>,
    Query(q): Query<PromotionIdQuery>,
) -> Result<Json<ApiResponse<Vec<PromotionRewardResponse>>>, AppError> {
    let repo = SqlxPromotionRewardRepository::new(state.pool.clone());
    let items = ListPromotionRewardsHandler::new(&repo)
        .handle(ListPromotionRewardsQuery {
            promotion_id: q.promotion_id,
        })
        .await?;
    let data = items.iter().map(PromotionRewardResponse::from).collect();
    Ok(Json(ApiResponse::ok(data)))
}

async fn update_promotion_reward(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<CreatePromotionRewardRequest>,
) -> Result<Json<ApiResponse<PromotionRewardResponse>>, AppError> {
    let reward_value = BigDecimal::from_str(&req.reward_value)
        .map_err(|_| AppError::validation("nilai hadiah promo tidak valid"))?;
    let max_discount_amount = req
        .max_discount_amount
        .as_deref()
        .map(BigDecimal::from_str)
        .transpose()
        .map_err(|_| AppError::validation("batas diskon maksimum tidak valid"))?;
    let repo = SqlxPromotionRewardRepository::new(state.pool.clone());
    let reward = UpdatePromotionRewardHandler::new(&repo)
        .handle(UpdatePromotionRewardCommand {
            id,
            reward_type: req.reward_type,
            target_type: req.target_type,
            target_id: req.target_id,
            reward_value,
            max_discount_amount,
            limit_per_customer: req.limit_per_customer,
        })
        .await?;
    Ok(Json(ApiResponse::ok(PromotionRewardResponse::from(
        &reward,
    ))))
}

async fn delete_promotion_reward(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let repo = SqlxPromotionRewardRepository::new(state.pool.clone());
    DeletePromotionRewardHandler::new(&repo)
        .handle(DeletePromotionRewardCommand { id })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn create_promotion_target_item(
    State(state): State<AppState>,
    Json(req): Json<CreatePromotionTargetItemRequest>,
) -> Result<(StatusCode, Json<ApiResponse<PromotionTargetItemResponse>>), AppError> {
    let repo = SqlxPromotionTargetItemRepository::new(state.pool.clone());
    let item = CreatePromotionTargetItemHandler::new(&repo)
        .handle(CreatePromotionTargetItemCommand {
            promotion_id: req.promotion_id,
            product_id: req.product_id,
            is_condition: req.is_condition,
        })
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(PromotionTargetItemResponse::from(&item))),
    ))
}

async fn list_promotion_target_items(
    State(state): State<AppState>,
    Query(q): Query<PromotionIdQuery>,
) -> Result<Json<ApiResponse<Vec<PromotionTargetItemResponse>>>, AppError> {
    let repo = SqlxPromotionTargetItemRepository::new(state.pool.clone());
    let items = ListPromotionTargetItemsHandler::new(&repo)
        .handle(ListPromotionTargetItemsQuery {
            promotion_id: q.promotion_id,
        })
        .await?;
    let data = items
        .iter()
        .map(PromotionTargetItemResponse::from)
        .collect();
    Ok(Json(ApiResponse::ok(data)))
}

async fn delete_promotion_target_item(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let repo = SqlxPromotionTargetItemRepository::new(state.pool.clone());
    DeletePromotionTargetItemHandler::new(&repo)
        .handle(DeletePromotionTargetItemCommand { id })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn create_promotion_usage_log(
    State(state): State<AppState>,
    Json(req): Json<CreatePromotionUsageLogRequest>,
) -> Result<(StatusCode, Json<ApiResponse<PromotionUsageLogResponse>>), AppError> {
    let repo = SqlxPromotionUsageLogRepository::new(state.pool.clone());
    let mut uow = UnitOfWork::begin(&state.pool).await?;
    let log = CreatePromotionUsageLogHandler::new(&repo)
        .handle(
            &mut uow,
            CreatePromotionUsageLogCommand {
                promotion_id: req.promotion_id,
                customer_id: req.customer_id,
                product_id: req.product_id,
                usage_date: req.usage_date,
                qty_used: req.qty_used,
            },
        )
        .await?;
    uow.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(PromotionUsageLogResponse::from(&log))),
    ))
}

async fn list_promotion_usage_logs(
    State(state): State<AppState>,
    Query(q): Query<PromotionIdQuery>,
) -> Result<Json<ApiResponse<Vec<PromotionUsageLogResponse>>>, AppError> {
    let repo = SqlxPromotionUsageLogRepository::new(state.pool.clone());
    let items = ListPromotionUsageLogsHandler::new(&repo)
        .handle(ListPromotionUsageLogsQuery {
            promotion_id: q.promotion_id,
        })
        .await?;
    let data = items.iter().map(PromotionUsageLogResponse::from).collect();
    Ok(Json(ApiResponse::ok(data)))
}

#[derive(Deserialize)]
struct SalesItemPromotionListQuery {
    pos_invoice_item_id: Option<Uuid>,
    promotion_id: Option<Uuid>,
}

async fn create_sales_item_promotion(
    State(state): State<AppState>,
    Json(req): Json<CreateSalesItemPromotionRequest>,
) -> Result<(StatusCode, Json<ApiResponse<SalesItemPromotionResponse>>), AppError> {
    let discount_amount = BigDecimal::from_str(&req.discount_amount)
        .map_err(|_| AppError::validation("nilai diskon tidak valid"))?;
    let store_burden = BigDecimal::from_str(&req.store_burden)
        .map_err(|_| AppError::validation("beban toko tidak valid"))?;
    let supplier_burden = BigDecimal::from_str(&req.supplier_burden)
        .map_err(|_| AppError::validation("beban supplier tidak valid"))?;
    let repo = SqlxSalesItemPromotionRepository::new(state.pool.clone());
    let mut uow = UnitOfWork::begin(&state.pool).await?;
    let record = CreateSalesItemPromotionHandler::new(&repo)
        .handle(
            &mut uow,
            CreateSalesItemPromotionCommand {
                pos_invoice_item_id: req.pos_invoice_item_id,
                promotion_id: req.promotion_id,
                discount_amount,
                store_burden,
                supplier_burden,
            },
        )
        .await?;
    uow.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(SalesItemPromotionResponse::from(&record))),
    ))
}

async fn list_sales_item_promotions(
    State(state): State<AppState>,
    Query(q): Query<SalesItemPromotionListQuery>,
) -> Result<Json<ApiResponse<Vec<SalesItemPromotionResponse>>>, AppError> {
    let repo = SqlxSalesItemPromotionRepository::new(state.pool.clone());
    let items = ListSalesItemPromotionsHandler::new(&repo)
        .handle(ListSalesItemPromotionsQuery {
            pos_invoice_item_id: q.pos_invoice_item_id,
            promotion_id: q.promotion_id,
        })
        .await?;
    let data = items.iter().map(SalesItemPromotionResponse::from).collect();
    Ok(Json(ApiResponse::ok(data)))
}

async fn create_point_exclusion(
    State(state): State<AppState>,
    Json(req): Json<CreatePointExclusionRequest>,
) -> Result<(StatusCode, Json<ApiResponse<PointExclusionResponse>>), AppError> {
    let repo = SqlxPointExclusionRepository::new(state.pool.clone());
    let pe = CreatePointExclusionHandler::new(&repo)
        .handle(CreatePointExclusionCommand {
            store_id: req.store_id,
            store_name: req.store_name,
            target_type: req.target_type,
            target_id: req.target_id,
            target_name: req.target_name,
            reason: req.reason,
        })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(PointExclusionResponse::from(&pe))),
    ))
}

async fn list_point_exclusions(
    State(state): State<AppState>,
    Query(params): Query<ListPointExclusionsParams>,
) -> Result<Json<ApiResponse<Vec<PointExclusionResponse>>>, AppError> {
    let repo = SqlxPointExclusionRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(POINT_EXCLUSION_DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);
    let items = ListPointExclusionsHandler::new(&repo)
        .handle(ListPointExclusionsQuery {
            store_id: params.store_id,
            limit,
            offset,
        })
        .await?;
    let data: Vec<PointExclusionResponse> =
        items.iter().map(PointExclusionResponse::from).collect();
    Ok(Json(ApiResponse::ok(data)))
}

async fn delete_point_exclusion(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id =
        Uuid::parse_str(&id).map_err(|_| AppError::validation("id point exclusion tidak valid"))?;
    let repo = SqlxPointExclusionRepository::new(state.pool.clone());
    DeletePointExclusionHandler::new(&repo)
        .handle(DeletePointExclusionCommand { id })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct ListPointExclusionsParams {
    pub store_id: Option<Uuid>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Deserialize)]
struct VoidPosInvoiceRequest {
    voided_by_id: Uuid,
    void_reason: String,
}

async fn void_pos_invoice(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<VoidPosInvoiceRequest>,
) -> Result<StatusCode, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id invoice tidak valid"))?;
    let invoice_repo = SqlxPosInvoiceRepository::new(state.pool.clone());
    let session_repo = SqlxPosSessionRepository::new(state.pool.clone());
    let return_repo = SqlxPosReturnRepository::new(state.pool.clone());
    let journal_repo = finance::infrastructure::repositories::journal_posting_repository::SqlxJournalPostingRepository::new();
    let inventory_repo = inventory::infrastructure::repositories::SqlxInventoryStockRepository::new(
        state.pool.clone(),
    );
    let mut uow = UnitOfWork::begin(&state.pool).await?;
    VoidPosInvoiceHandler::new(
        &invoice_repo,
        &session_repo,
        &return_repo,
        &inventory_repo,
        &journal_repo,
    )
    .handle(
        &mut uow,
        VoidPosInvoiceCommand {
            invoice_id: id,
            voided_by_id: req.voided_by_id,
            void_reason: req.void_reason,
        },
    )
    .await?;
    uow.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn get_pos_session_x_report(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<crate::domain::pos_report::PosSessionXReport>>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id sesi tidak valid"))?;
    let session_repo = SqlxPosSessionRepository::new(state.pool.clone());
    let invoice_repo = SqlxPosInvoiceRepository::new(state.pool.clone());
    let return_repo = SqlxPosReturnRepository::new(state.pool.clone());
    let register_repo = SqlxPosRegisterRepository::new(state.pool.clone());
    let report = GetPosSessionXReportHandler::new(
        &session_repo,
        &invoice_repo,
        &return_repo,
        &register_repo,
    )
    .handle(GetPosSessionXReportQuery { session_id: id })
    .await?;
    Ok(Json(ApiResponse::ok(report)))
}
