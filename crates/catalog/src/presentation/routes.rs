//! Handler HTTP dan router resource `brands`.
//!
//! Handler hanya: ekstrak input → validasi bentuk → panggil command/query →
//! bentuk response. Tidak ada SQL di sini (`rules.md` 11.1).

use bigdecimal::BigDecimal;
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
            create_product::{CreateProductCommand, CreateProductHandler},
            create_tax::{CreateTaxCommand, CreateTaxHandler},
            create_uom::{CreateUomCommand, CreateUomHandler},
            deactivate_brand::{DeactivateBrandCommand, DeactivateBrandHandler},
            deactivate_category::{DeactivateCategoryCommand, DeactivateCategoryHandler},
            deactivate_product::{DeactivateProductCommand, DeactivateProductHandler},
            deactivate_tax::{DeactivateTaxCommand, DeactivateTaxHandler},
            deactivate_uom::{DeactivateUomCommand, DeactivateUomHandler},
        },
        queries::{
            get_brand::{GetBrandHandler, GetBrandQuery},
            get_category::{GetCategoryHandler, GetCategoryQuery},
            get_product::{GetProductHandler, GetProductQuery},
            get_tax::{GetTaxHandler, GetTaxQuery},
            get_uom::{GetUomHandler, GetUomQuery},
            list_brands::{self, ListBrandsHandler, ListBrandsQuery},
            list_categories::{self, ListCategoriesHandler, ListCategoriesQuery},
            list_products::{self, ListProductsHandler, ListProductsQuery},
            list_taxes::{self, ListTaxesHandler, ListTaxesQuery},
            list_uoms::{self, ListUomsHandler, ListUomsQuery},
        },
    },
    infrastructure::repositories::{
        brand_repository::SqlxBrandRepository, category_repository::SqlxCategoryRepository,
        product_repository::SqlxProductRepository, tax_repository::SqlxTaxRepository,
        uom_repository::SqlxUomRepository,
    },
    presentation::dto::{
                BrandResponse, CategoryResponse, CreateBrandRequest, CreateCategoryRequest,
        CreateProductRequest, CreateTaxRequest, CreateUomRequest, ListBrandsParams,
        ListCategoriesParams, ListProductsParams, ListTaxesParams, ListUomsParams,
        ProductResponse, TaxResponse, UomResponse,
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
        .route("/api/v1/catalog/products", get(list_products).post(create_product))
        .route(
            "/api/v1/catalog/products/{id}",
            get(get_product).delete(deactivate_product),
        )
        .route("/api/v1/catalog/taxes", get(list_taxes).post(create_tax))
        .route(
            "/api/v1/catalog/taxes/{id}",
            get(get_tax).delete(deactivate_tax),
        )
        .route("/api/v1/catalog/uoms", get(list_uoms).post(create_uom))
        .route(
            "/api/v1/catalog/uoms/{id}",
            get(get_uom).delete(deactivate_uom),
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

/// `POST /api/v1/catalog/uoms` → `201` berisi satuan yang baru dibuat.
async fn create_uom(
    State(state): State<AppState>,
    Json(req): Json<CreateUomRequest>,
) -> Result<(StatusCode, Json<ApiResponse<UomResponse>>), AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let repo = SqlxUomRepository::new(state.pool.clone());

    let id = CreateUomHandler::new(&repo)
        .handle(CreateUomCommand {
            code: req.code,
            name: req.name,
            abbreviation: req.abbreviation,
        })
        .await?;

    let uom = GetUomHandler::new(&repo).handle(GetUomQuery { id }).await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(UomResponse::from(&uom))),
    ))
}

/// `GET /api/v1/catalog/uoms?page=1&limit=20` → daftar + `meta` paginasi.
async fn list_uoms(
    State(state): State<AppState>,
    Query(params): Query<ListUomsParams>,
) -> Result<Json<ApiResponse<Vec<UomResponse>>>, AppError> {
    let repo = SqlxUomRepository::new(state.pool.clone());

    let hasil = ListUomsHandler::new(&repo)
        .handle(ListUomsQuery {
            page: params.page.unwrap_or(1),
            limit: params.limit.unwrap_or(list_uoms::DEFAULT_LIMIT),
        })
        .await?;

    let data: Vec<UomResponse> = hasil.items.iter().map(UomResponse::from).collect();
    let meta = Meta::new(hasil.page, hasil.limit, hasil.total);

    Ok(Json(ApiResponse::with_meta(data, meta)))
}

/// `GET /api/v1/catalog/uoms/{id}` → `404` bila tidak ada.
async fn get_uom(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<UomResponse>>, AppError> {
    let id = parse_uom_id(&id)?;
    let repo = SqlxUomRepository::new(state.pool.clone());

    let uom = GetUomHandler::new(&repo).handle(GetUomQuery { id }).await?;

    Ok(Json(ApiResponse::ok(UomResponse::from(&uom))))
}

/// `DELETE /api/v1/catalog/uoms/{id}` → `204` tanpa body (satuan dinonaktifkan).
async fn deactivate_uom(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = parse_uom_id(&id)?;
    let repo = SqlxUomRepository::new(state.pool.clone());

    DeactivateUomHandler::new(&repo)
        .handle(DeactivateUomCommand { id })
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

/// Mengubah path parameter menjadi UUID dengan pesan berbahasa Indonesia.
fn parse_uom_id(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|_| AppError::validation("id satuan bukan UUID yang valid"))
}


/// `POST /api/v1/catalog/taxes` → `201` berisi pajak yang baru dibuat.
async fn create_tax(
    State(state): State<AppState>,
    Json(req): Json<CreateTaxRequest>,
) -> Result<(StatusCode, Json<ApiResponse<TaxResponse>>), AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let rate: BigDecimal = req
        .rate
        .parse()
        .map_err(|_| AppError::validation("tarif pajak bukan desimal yang valid"))?;

    let repo = SqlxTaxRepository::new(state.pool.clone());

    let id = CreateTaxHandler::new(&repo)
        .handle(CreateTaxCommand {
            code: req.code,
            name: req.name,
            rate,
        })
        .await?;

    let tax = GetTaxHandler::new(&repo).handle(GetTaxQuery { id }).await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(TaxResponse::from(&tax))),
    ))
}

/// `GET /api/v1/catalog/taxes?page=1&limit=20` → daftar + `meta` paginasi.
async fn list_taxes(
    State(state): State<AppState>,
    Query(params): Query<ListTaxesParams>,
) -> Result<Json<ApiResponse<Vec<TaxResponse>>>, AppError> {
    let repo = SqlxTaxRepository::new(state.pool.clone());

    let hasil = ListTaxesHandler::new(&repo)
        .handle(ListTaxesQuery {
            page: params.page.unwrap_or(1),
            limit: params.limit.unwrap_or(list_taxes::DEFAULT_LIMIT),
        })
        .await?;

    let data: Vec<TaxResponse> = hasil.items.iter().map(TaxResponse::from).collect();
    let meta = Meta::new(hasil.page, hasil.limit, hasil.total);

    Ok(Json(ApiResponse::with_meta(data, meta)))
}

/// `GET /api/v1/catalog/taxes/{id}` → `404` bila tidak ada.
async fn get_tax(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<TaxResponse>>, AppError> {
    let id = parse_tax_id(&id)?;
    let repo = SqlxTaxRepository::new(state.pool.clone());

    let tax = GetTaxHandler::new(&repo).handle(GetTaxQuery { id }).await?;

    Ok(Json(ApiResponse::ok(TaxResponse::from(&tax))))
}

/// `DELETE /api/v1/catalog/taxes/{id}` → `204` tanpa body (pajak dinonaktifkan).
async fn deactivate_tax(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = parse_tax_id(&id)?;
    let repo = SqlxTaxRepository::new(state.pool.clone());

    DeactivateTaxHandler::new(&repo)
        .handle(DeactivateTaxCommand { id })
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

/// Mengubah path parameter menjadi UUID dengan pesan berbahasa Indonesia.
fn parse_tax_id(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|_| AppError::validation("id pajak bukan UUID yang valid"))
}


/// `POST /api/v1/catalog/products` → `201` berisi produk yang baru dibuat.
async fn create_product(
    State(state): State<AppState>,
    Json(req): Json<CreateProductRequest>,
) -> Result<(StatusCode, Json<ApiResponse<ProductResponse>>), AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let price: BigDecimal = req
        .price
        .parse()
        .map_err(|_| AppError::validation("harga bukan desimal yang valid"))?;

    let cost_price = req
        .cost_price
        .as_deref()
        .map(str::parse::<BigDecimal>)
        .transpose()
        .map_err(|_| AppError::validation("harga pokok bukan desimal yang valid"))?;

    let repo = SqlxProductRepository::new(state.pool.clone());

    let id = CreateProductHandler::new(&repo)
        .handle(CreateProductCommand {
            sku: req.sku,
            name: req.name,
            description: req.description,
            category_id: req.category_id,
            brand_id: req.brand_id,
            price,
            cost_price,
            stock_quantity: req.stock_quantity.unwrap_or(0),
            is_tracked: req.is_tracked,
        })
        .await?;

    let product = GetProductHandler::new(&repo).handle(GetProductQuery { id }).await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(ProductResponse::from(&product))),
    ))
}

/// `GET /api/v1/catalog/products` dengan filter + paginasi.
async fn list_products(
    State(state): State<AppState>,
    Query(params): Query<ListProductsParams>,
) -> Result<Json<ApiResponse<Vec<ProductResponse>>>, AppError> {
    let repo = SqlxProductRepository::new(state.pool.clone());

    let hasil = ListProductsHandler::new(&repo)
        .handle(ListProductsQuery {
            page: params.page.unwrap_or(1),
            limit: params.limit.unwrap_or(list_products::DEFAULT_LIMIT),
            category_id: params.category_id,
            brand_id: params.brand_id,
            is_active: params.is_active,
            search: params.search,
        })
        .await?;

    let data: Vec<ProductResponse> = hasil.items.iter().map(ProductResponse::from).collect();
    let meta = Meta::new(hasil.page, hasil.limit, hasil.total);

    Ok(Json(ApiResponse::with_meta(data, meta)))
}

/// `GET /api/v1/catalog/products/{id}` → `404` bila tidak ada.
async fn get_product(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<ProductResponse>>, AppError> {
    let id = parse_product_id(&id)?;
    let repo = SqlxProductRepository::new(state.pool.clone());

    let product = GetProductHandler::new(&repo)
        .handle(GetProductQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(ProductResponse::from(&product))))
}

/// `DELETE /api/v1/catalog/products/{id}` → `204` (produk dinonaktifkan).
async fn deactivate_product(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = parse_product_id(&id)?;
    let repo = SqlxProductRepository::new(state.pool.clone());

    DeactivateProductHandler::new(&repo)
        .handle(DeactivateProductCommand { id })
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

/// Mengubah path parameter menjadi UUID dengan pesan berbahasa Indonesia.
fn parse_product_id(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|_| AppError::validation("id produk bukan UUID yang valid"))
}
