//! Handler HTTP dan router resource `brands`.
//!
//! Handler hanya: ekstrak input → validasi bentuk → panggil command/query →
//! bentuk response. Tidak ada SQL di sini (`rules.md` 11.1).

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
};
use shared::{
    error::AppError,
    response::{ApiResponse, Meta},
    state::AppState,
};
use uuid::Uuid;
use validator::Validate;

use crate::{
    cqrs::{
        commands::{
            create_brand::{CreateBrandCommand, CreateBrandHandler},
            deactivate_brand::{DeactivateBrandCommand, DeactivateBrandHandler},
        },
        queries::{
            get_brand::{GetBrandHandler, GetBrandQuery},
            list_brands::{self, ListBrandsHandler, ListBrandsQuery},
        },
    },
    infrastructure::repositories::brand_repository::SqlxBrandRepository,
    presentation::dto::{BrandResponse, CreateBrandRequest, ListBrandsParams},
};

/// Router resource brand. Digabung ke router privat di `apps/api`.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/catalog/brands",
            get(list_brands).post(create_brand),
        )
        .route(
            "/api/v1/catalog/brands/{id}",
            get(get_brand).delete(deactivate_brand),
        )
}

/// `POST /api/v1/catalog/brands` → `201` berisi brand yang baru dibuat.
async fn create_brand(
    State(state): State<AppState>,
    Json(req): Json<CreateBrandRequest>,
) -> Result<(StatusCode, Json<ApiResponse<BrandResponse>>), AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let repo = SqlxBrandRepository::new(state.pool.clone());

    let id = CreateBrandHandler::new(&repo)
        .handle(CreateBrandCommand {
            name: req.name,
            description: req.description,
        })
        .await?;

    let brand = GetBrandHandler::new(&repo)
        .handle(GetBrandQuery { id })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(BrandResponse::from(&brand))),
    ))
}

/// `GET /api/v1/catalog/brands?page=1&limit=20` → daftar + `meta` paginasi.
async fn list_brands(
    State(state): State<AppState>,
    Query(params): Query<ListBrandsParams>,
) -> Result<Json<ApiResponse<Vec<BrandResponse>>>, AppError> {
    let repo = SqlxBrandRepository::new(state.pool.clone());

    let hasil = ListBrandsHandler::new(&repo)
        .handle(ListBrandsQuery {
            page: params.page.unwrap_or(1),
            limit: params.limit.unwrap_or(list_brands::DEFAULT_LIMIT),
        })
        .await?;

    let data: Vec<BrandResponse> = hasil.items.iter().map(BrandResponse::from).collect();
    let meta = Meta::new(hasil.page, hasil.limit, hasil.total);

    Ok(Json(ApiResponse::with_meta(data, meta)))
}

/// `GET /api/v1/catalog/brands/{id}` → `404` bila tidak ada.
async fn get_brand(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<BrandResponse>>, AppError> {
    let id = parse_id(&id)?;
    let repo = SqlxBrandRepository::new(state.pool.clone());

    let brand = GetBrandHandler::new(&repo)
        .handle(GetBrandQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(BrandResponse::from(&brand))))
}

/// `DELETE /api/v1/catalog/brands/{id}` → `204` tanpa body (brand dinonaktifkan).
async fn deactivate_brand(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = parse_id(&id)?;
    let repo = SqlxBrandRepository::new(state.pool.clone());

    DeactivateBrandHandler::new(&repo)
        .handle(DeactivateBrandCommand { id })
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

/// Mengubah path parameter menjadi UUID dengan pesan berbahasa Indonesia.
fn parse_id(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|_| AppError::validation("id brand bukan UUID yang valid"))
}
