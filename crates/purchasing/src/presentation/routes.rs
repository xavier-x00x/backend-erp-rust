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
            create_product_supplier::{CreateProductSupplierCommand, CreateProductSupplierHandler},
            create_supplier::{CreateSupplierCommand, CreateSupplierHandler},
        },
        queries::{
            get_product_supplier::{GetProductSupplierHandler, GetProductSupplierQuery},
            get_supplier::{GetSupplierHandler, GetSupplierQuery},
            list_product_suppliers::{
                DEFAULT_LIMIT as PS_DEFAULT_LIMIT, ListProductSuppliersHandler,
                ListProductSuppliersQuery,
            },
            list_suppliers::{DEFAULT_LIMIT, ListSuppliersHandler, ListSuppliersQuery},
        },
    },
    infrastructure::repositories::{
        product_supplier_repository::SqlxProductSupplierRepository,
        supplier_repository::SqlxSupplierRepository,
    },
    presentation::dto::{
        CreateProductSupplierRequest, CreateSupplierRequest, ProductSupplierResponse,
        SupplierResponse,
    },
};

/// Router resource purchasing. Digabung ke router privat di `apps/api`.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/purchasing/suppliers",
            get(list_suppliers).post(create_supplier),
        )
        .route("/api/v1/purchasing/suppliers/{id}", get(get_supplier))
        .route(
            "/api/v1/purchasing/product-suppliers",
            get(list_product_suppliers).post(create_product_supplier),
        )
        .route(
            "/api/v1/purchasing/product-suppliers/{id}",
            get(get_product_supplier),
        )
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

/// `POST /api/v1/purchasing/product-suppliers` → `201` berisi hubungan baru.
async fn create_product_supplier(
    State(state): State<AppState>,
    Json(req): Json<CreateProductSupplierRequest>,
) -> Result<(StatusCode, Json<ApiResponse<ProductSupplierResponse>>), AppError> {
    let repo = SqlxProductSupplierRepository::new(state.pool.clone());

    let item = CreateProductSupplierHandler::new(&repo)
        .handle(CreateProductSupplierCommand {
            product_id: req.product_id,
            supplier_id: req.supplier_id,
            lead_time_days: req.lead_time_days,
            min_order_quantity: req.min_order_quantity,
            preferred_price: req.preferred_price,
        })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(ProductSupplierResponse::from(&item))),
    ))
}

/// `GET /api/v1/purchasing/product-suppliers` dengan filter produk + paginasi.
async fn list_product_suppliers(
    State(state): State<AppState>,
    Query(params): Query<ListProductSuppliersParams>,
) -> Result<Json<ApiResponse<Vec<ProductSupplierResponse>>>, AppError> {
    let repo = SqlxProductSupplierRepository::new(state.pool.clone());

    let items = ListProductSuppliersHandler::new(&repo)
        .handle(ListProductSuppliersQuery {
            product_id: params.product_id,
            limit: params.limit.unwrap_or(PS_DEFAULT_LIMIT),
            offset: params.offset.unwrap_or(0),
        })
        .await?;
    let data: Vec<ProductSupplierResponse> =
        items.iter().map(ProductSupplierResponse::from).collect();

    Ok(Json(ApiResponse::ok(data)))
}

/// `GET /api/v1/purchasing/product-suppliers/{id}` → `404` bila tidak ada.
async fn get_product_supplier(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<ProductSupplierResponse>>, AppError> {
    let id = Uuid::parse_str(&id)
        .map_err(|_| AppError::validation("id hubungan produk-supplier tidak valid"))?;
    let repo = SqlxProductSupplierRepository::new(state.pool.clone());

    let item = GetProductSupplierHandler::new(&repo)
        .handle(GetProductSupplierQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(ProductSupplierResponse::from(&item))))
}

#[derive(Deserialize)]
struct ListSuppliersParams {
    limit: Option<u32>,
    offset: Option<u32>,
}

#[derive(Deserialize)]
struct ListProductSuppliersParams {
    product_id: Option<Uuid>,
    limit: Option<u32>,
    offset: Option<u32>,
}
