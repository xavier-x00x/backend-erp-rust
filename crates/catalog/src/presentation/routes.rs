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
            create_category::{CreateCategoryCommand, CreateCategoryHandler},
            deactivate_brand::{DeactivateBrandCommand, DeactivateBrandHandler},
            deactivate_category::{DeactivateCategoryCommand, DeactivateCategoryHandler},
        },
        queries::{
            get_brand::{GetBrandHandler, GetBrandQuery},
            get_category::{GetCategoryHandler, GetCategoryQuery},
            list_brands::{self, ListBrandsHandler, ListBrandsQuery},
            list_categories::{self, ListCategoriesHandler, ListCategoriesQuery},
        },
    },
    infrastructure::repositories::{
        brand_repository::SqlxBrandRepository, category_repository::SqlxCategoryRepository,
    },
    presentation::dto::{
        BrandResponse, CategoryResponse, CreateBrandRequest, CreateCategoryRequest,
        ListBrandsParams, ListCategoriesParams,
    },
};

/// Router resource catalog. Digabung ke router privat di `apps/api`.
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
        .route(
            "/api/v1/catalog/categories",
            get(list_categories).post(create_category),
        )
        .route(
            "/api/v1/catalog/categories/{id}",
            get(get_category).delete(deactivate_category),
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

/// `POST /api/v1/catalog/categories` → `201` berisi kategori yang baru dibuat.
async fn create_category(
    State(state): State<AppState>,
    Json(req): Json<CreateCategoryRequest>,
) -> Result<(StatusCode, Json<ApiResponse<CategoryResponse>>), AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let repo = SqlxCategoryRepository::new(state.pool.clone());

    let id = CreateCategoryHandler::new(&repo)
        .handle(CreateCategoryCommand {
            name: req.name,
            description: req.description,
            parent_id: req.parent_id,
            sort_order: req.sort_order.unwrap_or(0),
        })
        .await?;

    let category = GetCategoryHandler::new(&repo)
        .handle(GetCategoryQuery { id })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(CategoryResponse::from(&category))),
    ))
}

/// `GET /api/v1/catalog/categories?page=1&limit=20` → daftar + `meta` paginasi.
async fn list_categories(
    State(state): State<AppState>,
    Query(params): Query<ListCategoriesParams>,
) -> Result<Json<ApiResponse<Vec<CategoryResponse>>>, AppError> {
    let repo = SqlxCategoryRepository::new(state.pool.clone());

    let hasil = ListCategoriesHandler::new(&repo)
        .handle(ListCategoriesQuery {
            page: params.page.unwrap_or(1),
            limit: params.limit.unwrap_or(list_categories::DEFAULT_LIMIT),
        })
        .await?;

    let data: Vec<CategoryResponse> = hasil.items.iter().map(CategoryResponse::from).collect();
    let meta = Meta::new(hasil.page, hasil.limit, hasil.total);

    Ok(Json(ApiResponse::with_meta(data, meta)))
}

/// `GET /api/v1/catalog/categories/{id}` → `404` bila tidak ada.
async fn get_category(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<CategoryResponse>>, AppError> {
    let id = parse_category_id(&id)?;
    let repo = SqlxCategoryRepository::new(state.pool.clone());

    let category = GetCategoryHandler::new(&repo)
        .handle(GetCategoryQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(CategoryResponse::from(&category))))
}

/// `DELETE /api/v1/catalog/categories/{id}` → `204` tanpa body (kategori dinonaktifkan).
async fn deactivate_category(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = parse_category_id(&id)?;
    let repo = SqlxCategoryRepository::new(state.pool.clone());

    DeactivateCategoryHandler::new(&repo)
        .handle(DeactivateCategoryCommand { id })
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

/// Mengubah path parameter menjadi UUID dengan pesan berbahasa Indonesia.
fn parse_category_id(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|_| AppError::validation("id kategori bukan UUID yang valid"))
}
