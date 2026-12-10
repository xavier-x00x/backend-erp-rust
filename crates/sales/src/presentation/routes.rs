//! Handler HTTP dan router resource `customers` dan `pos-registers`.
//!
//! Handler hanya: ekstrak input → panggil command/query → bentuk response.
//! Tidak ada SQL di sini (`rules.md` 11.1).

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
};
use bigdecimal::BigDecimal;
use serde::Deserialize;
use shared::{error::AppError, response::ApiResponse, state::AppState};
use uuid::Uuid;

use crate::{
    cqrs::{
        commands::{
            create_customer::{CreateCustomerCommand, CreateCustomerHandler},
            create_pos_register::{CreatePosRegisterCommand, CreatePosRegisterHandler},
            deactivate_customer::{DeactivateCustomerCommand, DeactivateCustomerHandler},
            deactivate_pos_register::{DeactivatePosRegisterCommand, DeactivatePosRegisterHandler},
            update_customer::{UpdateCustomerCommand, UpdateCustomerHandler},
            update_pos_register::{UpdatePosRegisterCommand, UpdatePosRegisterHandler},
        },
        queries::{
            get_customer::{GetCustomerHandler, GetCustomerQuery},
            get_pos_register::{GetPosRegisterHandler, GetPosRegisterQuery},
            list_customers::{
                DEFAULT_LIMIT as CUSTOMER_DEFAULT_LIMIT, ListCustomersHandler, ListCustomersQuery,
            },
            list_pos_registers::{
                DEFAULT_LIMIT as POS_REGISTER_DEFAULT_LIMIT, ListPosRegistersHandler,
                ListPosRegistersQuery,
            },
        },
    },
    domain::pos_register::PosRegisterStatus,
    infrastructure::repositories::{SqlxCustomerRepository, SqlxPosRegisterRepository},
    presentation::dto::{
        CreateCustomerRequest, CreatePosRegisterRequest, CustomerResponse, PosRegisterResponse,
        UpdateCustomerRequest, UpdatePosRegisterRequest,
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
            "/api/v1/sales/pos-registers",
            get(list_pos_registers).post(create_pos_register),
        )
        .route(
            "/api/v1/sales/pos-registers/{id}",
            get(get_pos_register)
                .put(update_pos_register)
                .delete(deactivate_pos_register),
        )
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
    let register = CreatePosRegisterHandler::new(&repo)
        .handle(CreatePosRegisterCommand {
            name: req.name,
            code: req.code,
            starting_cash,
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

fn parse_money(value: &str) -> Result<BigDecimal, AppError> {
    value
        .trim()
        .parse::<BigDecimal>()
        .map_err(|_| AppError::validation("starting_cash bukan angka desimal valid"))
}
