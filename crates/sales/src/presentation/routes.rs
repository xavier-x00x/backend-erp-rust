//! Handler HTTP dan router resource `customers`.
//!
//! Handler hanya: ekstrak input → panggil command/query → bentuk response.
//! Tidak ada SQL di sini (`rules.md` 11.1).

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
            create_customer::{CreateCustomerCommand, CreateCustomerHandler},
            deactivate_customer::{DeactivateCustomerCommand, DeactivateCustomerHandler},
            update_customer::{UpdateCustomerCommand, UpdateCustomerHandler},
        },
        queries::{
            get_customer::{GetCustomerHandler, GetCustomerQuery},
            list_customers::{
                DEFAULT_LIMIT as CUSTOMER_DEFAULT_LIMIT, ListCustomersHandler, ListCustomersQuery,
            },
        },
    },
    infrastructure::repositories::SqlxCustomerRepository,
    presentation::dto::{CreateCustomerRequest, CustomerResponse, UpdateCustomerRequest},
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
