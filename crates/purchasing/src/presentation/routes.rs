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
        commands::create_supplier::{CreateSupplierCommand, CreateSupplierHandler},
        queries::{
            get_supplier::{GetSupplierHandler, GetSupplierQuery},
            list_suppliers::{DEFAULT_LIMIT, ListSuppliersHandler, ListSuppliersQuery},
        },
    },
    infrastructure::repositories::supplier_repository::SqlxSupplierRepository,
    presentation::dto::{CreateSupplierRequest, SupplierResponse},
};

/// Router resource purchasing. Digabung ke router privat di `apps/api`.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/purchasing/suppliers",
            get(list_suppliers).post(create_supplier),
        )
        .route("/api/v1/purchasing/suppliers/{id}", get(get_supplier))
}

/// `POST /api/v1/purchasing/suppliers` → `201` berisi supplier baru.
async fn create_supplier(
    State(state): State<AppState>,
    Json(req): Json<CreateSupplierRequest>,
) -> Result<(StatusCode, Json<ApiResponse<SupplierResponse>>), AppError> {
    let repo = SqlxSupplierRepository::new(state.pool.clone());

    let supplier = CreateSupplierHandler::new(&repo)
        .handle(CreateSupplierCommand {
            code: req.code,
            name: req.name,
            contact_person: req.contact_person,
            email: req.email,
            phone: req.phone,
            address: req.address,
        })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(SupplierResponse::from(&supplier))),
    ))
}

/// `GET /api/v1/purchasing/suppliers` dengan paginasi.
async fn list_suppliers(
    State(state): State<AppState>,
    Query(params): Query<ListSuppliersParams>,
) -> Result<Json<ApiResponse<Vec<SupplierResponse>>>, AppError> {
    let repo = SqlxSupplierRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);

    let suppliers = ListSuppliersHandler::new(&repo)
        .handle(ListSuppliersQuery { limit, offset })
        .await?;
    let data: Vec<SupplierResponse> = suppliers.iter().map(SupplierResponse::from).collect();

    Ok(Json(ApiResponse::ok(data)))
}

/// `GET /api/v1/purchasing/suppliers/{id}` → `404` bila tidak ada.
async fn get_supplier(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<SupplierResponse>>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id supplier tidak valid"))?;
    let repo = SqlxSupplierRepository::new(state.pool.clone());

    let supplier = GetSupplierHandler::new(&repo)
        .handle(GetSupplierQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(SupplierResponse::from(&supplier))))
}

#[derive(Deserialize)]
struct ListSuppliersParams {
    limit: Option<u32>,
    offset: Option<u32>,
}
