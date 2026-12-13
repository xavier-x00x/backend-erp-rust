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
use bigdecimal::BigDecimal;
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
            create_price_list::{CreatePriceListCommand, CreatePriceListHandler},
            create_price_list_item::{CreatePriceListItemCommand, CreatePriceListItemHandler},
            create_product::{CreateProductCommand, CreateProductHandler},
            create_product_composition::{
                CreateProductCompositionCommand, CreateProductCompositionHandler,
            },
            create_product_price::{CreateProductPriceCommand, CreateProductPriceHandler},
            create_product_uom_conversion::{
                CreateProductUomConversionCommand, CreateProductUomConversionHandler,
            },
            create_tax::{CreateTaxCommand, CreateTaxHandler},
            create_uom::{CreateUomCommand, CreateUomHandler},
            deactivate_brand::{DeactivateBrandCommand, DeactivateBrandHandler},
            deactivate_category::{DeactivateCategoryCommand, DeactivateCategoryHandler},
            deactivate_price_list::{DeactivatePriceListCommand, DeactivatePriceListHandler},
            deactivate_product::{DeactivateProductCommand, DeactivateProductHandler},
            deactivate_tax::{DeactivateTaxCommand, DeactivateTaxHandler},
            deactivate_uom::{DeactivateUomCommand, DeactivateUomHandler},
            delete_price_list_item::{DeletePriceListItemCommand, DeletePriceListItemHandler},
            delete_product_composition::{
                DeleteProductCompositionCommand, DeleteProductCompositionHandler,
            },
            delete_product_price::{DeleteProductPriceCommand, DeleteProductPriceHandler},
            delete_product_uom_conversion::{
                DeleteProductUomConversionCommand, DeleteProductUomConversionHandler,
            },
            update_brand::{UpdateBrandCommand, UpdateBrandHandler},
            update_category::{UpdateCategoryCommand, UpdateCategoryHandler},
            update_price_list::{UpdatePriceListCommand, UpdatePriceListHandler},
            update_product::{UpdateProductCommand, UpdateProductHandler},
            update_product_composition::{
                UpdateProductCompositionCommand, UpdateProductCompositionHandler,
            },
            update_product_price::{UpdateProductPriceCommand, UpdateProductPriceHandler},
            update_product_uom_conversion::{
                UpdateProductUomConversionCommand, UpdateProductUomConversionHandler,
            },
            update_tax::{UpdateTaxCommand, UpdateTaxHandler},
            update_uom::{UpdateUomCommand, UpdateUomHandler},
        },
        queries::{
            get_brand::{GetBrandHandler, GetBrandQuery},
            get_category::{GetCategoryHandler, GetCategoryQuery},
            get_price_list::{GetPriceListHandler, GetPriceListQuery},
            get_price_list_item::{GetPriceListItemHandler, GetPriceListItemQuery},
            get_product::{GetProductHandler, GetProductQuery},
            get_product_composition::{GetProductCompositionHandler, GetProductCompositionQuery},
            get_product_price::{GetProductPriceHandler, GetProductPriceQuery},
            get_product_uom_conversion::{
                GetProductUomConversionHandler, GetProductUomConversionQuery,
            },
            get_tax::{GetTaxHandler, GetTaxQuery},
            get_uom::{GetUomHandler, GetUomQuery},
            list_brands::{self, ListBrandsHandler, ListBrandsQuery},
            list_categories::{self, ListCategoriesHandler, ListCategoriesQuery},
            list_price_list_items::{self, ListPriceListItemsHandler, ListPriceListItemsQuery},
            list_price_lists::{self, ListPriceListsHandler, ListPriceListsQuery},
            list_product_compositions::{
                self, ListProductCompositionsHandler, ListProductCompositionsQuery,
            },
            list_product_prices::{self, ListProductPricesHandler, ListProductPricesQuery},
            list_product_uom_conversions::{
                self, ListProductUomConversionsHandler, ListProductUomConversionsQuery,
            },
            list_products::{self, ListProductsHandler, ListProductsQuery},
            list_taxes::{self, ListTaxesHandler, ListTaxesQuery},
            list_uoms::{self, ListUomsHandler, ListUomsQuery},
        },
    },
    infrastructure::repositories::{
        brand_repository::SqlxBrandRepository, category_repository::SqlxCategoryRepository,
        price_list_item_repository::SqlxPriceListItemRepository,
        price_list_repository::SqlxPriceListRepository,
        product_composition_repository::SqlxProductCompositionRepository,
        product_price_repository::SqlxProductPriceRepository,
        product_repository::SqlxProductRepository,
        product_uom_conversion_repository::SqlxProductUomConversionRepository,
        tax_repository::SqlxTaxRepository, uom_repository::SqlxUomRepository,
    },
    presentation::dto::{
        BrandResponse, CategoryResponse, CreateBrandRequest, CreateCategoryRequest,
        CreatePriceListItemRequest, CreatePriceListRequest, CreateProductCompositionRequest,
        CreateProductPriceRequest, CreateProductRequest, CreateProductUomConversionRequest,
        CreateTaxRequest, CreateUomRequest, ListBrandsParams, ListCategoriesParams,
        ListPriceListItemsParams, ListPriceListsParams, ListProductCompositionsParams,
        ListProductPricesParams, ListProductUomConversionsParams, ListProductsParams,
        ListTaxesParams, ListUomsParams, PriceListItemResponse, PriceListResponse,
        ProductCompositionResponse, ProductPriceResponse, ProductResponse,
        ProductUomConversionResponse, TaxResponse, UomResponse, UpdateBrandRequest,
        UpdateCategoryRequest, UpdatePriceListRequest, UpdateProductCompositionRequest,
        UpdateProductPriceRequest, UpdateProductRequest, UpdateProductUomConversionRequest,
        UpdateTaxRequest, UpdateUomRequest,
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
            get(get_brand).put(update_brand).delete(deactivate_brand),
        )
        .route(
            "/api/v1/catalog/categories",
            get(list_categories).post(create_category),
        )
        .route(
            "/api/v1/catalog/categories/{id}",
            get(get_category)
                .put(update_category)
                .delete(deactivate_category),
        )
        .route(
            "/api/v1/catalog/price-lists",
            get(list_price_lists).post(create_price_list),
        )
        .route(
            "/api/v1/catalog/price-lists/{id}",
            get(get_price_list)
                .put(update_price_list)
                .delete(deactivate_price_list),
        )
        .route(
            "/api/v1/catalog/price-list-items",
            get(list_price_list_items).post(create_price_list_item),
        )
        .route(
            "/api/v1/catalog/price-list-items/{id}",
            get(get_price_list_item).delete(delete_price_list_item),
        )
        .route(
            "/api/v1/catalog/product-compositions",
            get(list_product_compositions).post(create_product_composition),
        )
        .route(
            "/api/v1/catalog/product-compositions/{id}",
            get(get_product_composition)
                .put(update_product_composition)
                .delete(delete_product_composition),
        )
        .route(
            "/api/v1/catalog/product-prices",
            get(list_product_prices).post(create_product_price),
        )
        .route(
            "/api/v1/catalog/product-prices/{id}",
            get(get_product_price)
                .put(update_product_price)
                .delete(delete_product_price),
        )
        .route(
            "/api/v1/catalog/product-uom-conversions",
            get(list_product_uom_conversions).post(create_product_uom_conversion),
        )
        .route(
            "/api/v1/catalog/product-uom-conversions/{id}",
            get(get_product_uom_conversion)
                .put(update_product_uom_conversion)
                .delete(delete_product_uom_conversion),
        )
        .route(
            "/api/v1/catalog/products",
            get(list_products).post(create_product),
        )
        .route(
            "/api/v1/catalog/products/{id}",
            get(get_product)
                .put(update_product)
                .delete(deactivate_product),
        )
        .route("/api/v1/catalog/taxes", get(list_taxes).post(create_tax))
        .route(
            "/api/v1/catalog/taxes/{id}",
            get(get_tax).put(update_tax).delete(deactivate_tax),
        )
        .route("/api/v1/catalog/uoms", get(list_uoms).post(create_uom))
        .route(
            "/api/v1/catalog/uoms/{id}",
            get(get_uom).put(update_uom).delete(deactivate_uom),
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

    let product = GetProductHandler::new(&repo)
        .handle(GetProductQuery { id })
        .await?;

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

/// Mengubah string ISO-8601 menjadi timestamp, kosong menjadi `None`.
fn parse_optional_timestamp(raw: Option<String>) -> Result<Option<jiff::Timestamp>, AppError> {
    match raw {
        None => Ok(None),
        Some(value) if value.trim().is_empty() => Ok(None),
        Some(value) => value
            .trim()
            .parse::<jiff::Timestamp>()
            .map(Some)
            .map_err(|_| AppError::validation("format waktu tidak valid")),
    }
}

/// `POST /api/v1/catalog/price-lists` → `201`.
async fn create_price_list(
    State(state): State<AppState>,
    Json(req): Json<CreatePriceListRequest>,
) -> Result<(StatusCode, Json<ApiResponse<PriceListResponse>>), AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let starts_at = parse_optional_timestamp(req.starts_at)?;
    let ends_at = parse_optional_timestamp(req.ends_at)?;

    let repo = SqlxPriceListRepository::new(state.pool.clone());

    let id = CreatePriceListHandler::new(&repo)
        .handle(CreatePriceListCommand {
            name: req.name,
            description: req.description,
            starts_at,
            ends_at,
        })
        .await?;

    let price_list = GetPriceListHandler::new(&repo)
        .handle(GetPriceListQuery { id })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(PriceListResponse::from(&price_list))),
    ))
}

/// `GET /api/v1/catalog/price-lists` dengan paginasi.
async fn list_price_lists(
    State(state): State<AppState>,
    Query(params): Query<ListPriceListsParams>,
) -> Result<Json<ApiResponse<Vec<PriceListResponse>>>, AppError> {
    let repo = SqlxPriceListRepository::new(state.pool.clone());

    let hasil = ListPriceListsHandler::new(&repo)
        .handle(ListPriceListsQuery {
            page: params.page.unwrap_or(1),
            limit: params.limit.unwrap_or(list_price_lists::DEFAULT_LIMIT),
            is_active: params.is_active,
        })
        .await?;

    let data: Vec<PriceListResponse> = hasil.items.iter().map(PriceListResponse::from).collect();
    let meta = Meta::new(hasil.page, hasil.limit, hasil.total);

    Ok(Json(ApiResponse::with_meta(data, meta)))
}

/// `GET /api/v1/catalog/price-lists/{id}` → `404` bila tidak ada.
async fn get_price_list(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<PriceListResponse>>, AppError> {
    let id = parse_price_list_id(&id)?;
    let repo = SqlxPriceListRepository::new(state.pool.clone());

    let price_list = GetPriceListHandler::new(&repo)
        .handle(GetPriceListQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(PriceListResponse::from(&price_list))))
}

/// `DELETE /api/v1/catalog/price-lists/{id}` → `204` (dinonaktifkan).
async fn deactivate_price_list(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = parse_price_list_id(&id)?;
    let repo = SqlxPriceListRepository::new(state.pool.clone());

    DeactivatePriceListHandler::new(&repo)
        .handle(DeactivatePriceListCommand { id })
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

/// `POST /api/v1/catalog/price-list-items` → `201`.
async fn create_price_list_item(
    State(state): State<AppState>,
    Json(req): Json<CreatePriceListItemRequest>,
) -> Result<(StatusCode, Json<ApiResponse<PriceListItemResponse>>), AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let price: BigDecimal = req
        .price
        .parse()
        .map_err(|_| AppError::validation("harga bukan desimal yang valid"))?;

    let valid_from = parse_optional_timestamp(req.valid_from)?;
    let valid_until = parse_optional_timestamp(req.valid_until)?;

    let repo = SqlxPriceListItemRepository::new(state.pool.clone());

    let id = CreatePriceListItemHandler::new(&repo)
        .handle(CreatePriceListItemCommand {
            price_list_id: req.price_list_id,
            product_id: req.product_id,
            price,
            valid_from,
            valid_until,
        })
        .await?;

    let item = GetPriceListItemHandler::new(&repo)
        .handle(GetPriceListItemQuery { id })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(PriceListItemResponse::from(&item))),
    ))
}

/// `GET /api/v1/catalog/price-list-items` dengan filter + paginasi.
async fn list_price_list_items(
    State(state): State<AppState>,
    Query(params): Query<ListPriceListItemsParams>,
) -> Result<Json<ApiResponse<Vec<PriceListItemResponse>>>, AppError> {
    let repo = SqlxPriceListItemRepository::new(state.pool.clone());

    let hasil = ListPriceListItemsHandler::new(&repo)
        .handle(ListPriceListItemsQuery {
            page: params.page.unwrap_or(1),
            limit: params.limit.unwrap_or(list_price_list_items::DEFAULT_LIMIT),
            price_list_id: params.price_list_id,
            product_id: params.product_id,
        })
        .await?;

    let data: Vec<PriceListItemResponse> = hasil
        .items
        .iter()
        .map(PriceListItemResponse::from)
        .collect();
    let meta = Meta::new(hasil.page, hasil.limit, hasil.total);

    Ok(Json(ApiResponse::with_meta(data, meta)))
}

/// `GET /api/v1/catalog/price-list-items/{id}` → `404` bila tidak ada.
async fn get_price_list_item(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<PriceListItemResponse>>, AppError> {
    let id = parse_price_list_item_id(&id)?;
    let repo = SqlxPriceListItemRepository::new(state.pool.clone());

    let item = GetPriceListItemHandler::new(&repo)
        .handle(GetPriceListItemQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(PriceListItemResponse::from(&item))))
}

/// `DELETE /api/v1/catalog/price-list-items/{id}` → `204`.
async fn delete_price_list_item(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = parse_price_list_item_id(&id)?;
    let repo = SqlxPriceListItemRepository::new(state.pool.clone());

    DeletePriceListItemHandler::new(&repo)
        .handle(DeletePriceListItemCommand { id })
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

fn parse_price_list_id(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|_| AppError::validation("id daftar harga bukan UUID yang valid"))
}

fn parse_price_list_item_id(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|_| AppError::validation("id item harga bukan UUID yang valid"))
}

/// `POST /api/v1/catalog/product-compositions` → `201`.
async fn create_product_composition(
    State(state): State<AppState>,
    Json(req): Json<CreateProductCompositionRequest>,
) -> Result<(StatusCode, Json<ApiResponse<ProductCompositionResponse>>), AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let repo = SqlxProductCompositionRepository::new(state.pool.clone());

    let id = CreateProductCompositionHandler::new(&repo)
        .handle(CreateProductCompositionCommand {
            parent_product_id: req.parent_product_id,
            component_product_id: req.component_product_id,
            quantity: req.quantity,
            scrap_percentage: req.scrap_percentage,
            uom_id: req.uom_id,
            work_center_id: req.work_center_id,
        })
        .await?;

    let composition = GetProductCompositionHandler::new(&repo)
        .handle(GetProductCompositionQuery { id })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(ProductCompositionResponse::from(
            &composition,
        ))),
    ))
}

/// `GET /api/v1/catalog/product-compositions` dengan filter + paginasi.
async fn list_product_compositions(
    State(state): State<AppState>,
    Query(params): Query<ListProductCompositionsParams>,
) -> Result<Json<ApiResponse<Vec<ProductCompositionResponse>>>, AppError> {
    let repo = SqlxProductCompositionRepository::new(state.pool.clone());

    let hasil = ListProductCompositionsHandler::new(&repo)
        .handle(ListProductCompositionsQuery {
            page: params.page.unwrap_or(1),
            limit: params
                .limit
                .unwrap_or(list_product_compositions::DEFAULT_LIMIT),
            product_id: params.parent_product_id,
            component_product_id: params.component_product_id,
        })
        .await?;

    let data: Vec<ProductCompositionResponse> = hasil
        .items
        .iter()
        .map(ProductCompositionResponse::from)
        .collect();
    let meta = Meta::new(hasil.page, hasil.limit, hasil.total);

    Ok(Json(ApiResponse::with_meta(data, meta)))
}

/// `GET /api/v1/catalog/product-compositions/{id}` → `404` bila tidak ada.
async fn get_product_composition(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<ProductCompositionResponse>>, AppError> {
    let id = parse_product_composition_id(&id)?;
    let repo = SqlxProductCompositionRepository::new(state.pool.clone());

    let composition = GetProductCompositionHandler::new(&repo)
        .handle(GetProductCompositionQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(ProductCompositionResponse::from(
        &composition,
    ))))
}

/// `DELETE /api/v1/catalog/product-compositions/{id}` → `204`.
async fn delete_product_composition(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = parse_product_composition_id(&id)?;
    let repo = SqlxProductCompositionRepository::new(state.pool.clone());

    DeleteProductCompositionHandler::new(&repo)
        .handle(DeleteProductCompositionCommand { id })
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

/// `PUT /api/v1/catalog/brands/{id}` → `200`.
async fn update_brand(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateBrandRequest>,
) -> Result<Json<ApiResponse<BrandResponse>>, AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let id = parse_brand_id(&id)?;
    let repo = SqlxBrandRepository::new(state.pool.clone());

    let brand = UpdateBrandHandler::new(&repo)
        .handle(UpdateBrandCommand {
            id,
            name: req.name,
            description: req.description,
            is_active: req.is_active,
        })
        .await?;

    Ok(Json(ApiResponse::ok(BrandResponse::from(&brand))))
}

/// `PUT /api/v1/catalog/categories/{id}` → `200`.
async fn update_category(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateCategoryRequest>,
) -> Result<Json<ApiResponse<CategoryResponse>>, AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let id = parse_category_id(&id)?;
    let repo = SqlxCategoryRepository::new(state.pool.clone());

    let category = UpdateCategoryHandler::new(&repo)
        .handle(UpdateCategoryCommand {
            id,
            name: req.name,
            description: req.description,
            parent_id: req.parent_id,
            sort_order: req.sort_order,
            is_active: req.is_active,
        })
        .await?;

    Ok(Json(ApiResponse::ok(CategoryResponse::from(&category))))
}

fn parse_brand_id(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|_| AppError::validation("id brand bukan UUID yang valid"))
}

fn parse_product_composition_id(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw)
        .map_err(|_| AppError::validation("id komposisi produk bukan UUID yang valid"))
}

/// `POST /api/v1/catalog/product-prices` → `201`.
async fn create_product_price(
    State(state): State<AppState>,
    Json(req): Json<CreateProductPriceRequest>,
) -> Result<(StatusCode, Json<ApiResponse<ProductPriceResponse>>), AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let markup_pct: BigDecimal = if req.markup_pct.trim().is_empty() {
        BigDecimal::from(0)
    } else {
        req.markup_pct
            .trim()
            .parse()
            .map_err(|_| AppError::validation("persentase markup bukan desimal yang valid"))?
    };
    let sell_price: BigDecimal = req
        .sell_price
        .trim()
        .parse()
        .map_err(|_| AppError::validation("harga jual bukan desimal yang valid"))?;

    let repo = SqlxProductPriceRepository::new(state.pool.clone());

    let id = CreateProductPriceHandler::new(&repo)
        .handle(CreateProductPriceCommand {
            price_list_id: req.price_list_id,
            product_id: req.product_id,
            uom_id: req.uom_id,
            markup_pct,
            sell_price,
        })
        .await?;

    let price = GetProductPriceHandler::new(&repo)
        .handle(GetProductPriceQuery { id })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(ProductPriceResponse::from(&price))),
    ))
}

/// `GET /api/v1/catalog/product-prices` dengan filter + paginasi.
async fn list_product_prices(
    State(state): State<AppState>,
    Query(params): Query<ListProductPricesParams>,
) -> Result<Json<ApiResponse<Vec<ProductPriceResponse>>>, AppError> {
    let repo = SqlxProductPriceRepository::new(state.pool.clone());

    let hasil = ListProductPricesHandler::new(&repo)
        .handle(ListProductPricesQuery {
            page: params.page.unwrap_or(1),
            limit: params.limit.unwrap_or(list_product_prices::DEFAULT_LIMIT),
            price_list_id: params.price_list_id,
            product_id: params.product_id,
            uom_id: params.uom_id,
        })
        .await?;

    let data: Vec<ProductPriceResponse> =
        hasil.items.iter().map(ProductPriceResponse::from).collect();
    let meta = Meta::new(hasil.page, hasil.limit, hasil.total);

    Ok(Json(ApiResponse::with_meta(data, meta)))
}

/// `GET /api/v1/catalog/product-prices/{id}` → `404` bila tidak ada.
async fn get_product_price(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<ProductPriceResponse>>, AppError> {
    let id = parse_product_price_id(&id)?;
    let repo = SqlxProductPriceRepository::new(state.pool.clone());

    let price = GetProductPriceHandler::new(&repo)
        .handle(GetProductPriceQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(ProductPriceResponse::from(&price))))
}

/// `DELETE /api/v1/catalog/product-prices/{id}` → `204`.
async fn delete_product_price(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = parse_product_price_id(&id)?;
    let repo = SqlxProductPriceRepository::new(state.pool.clone());

    DeleteProductPriceHandler::new(&repo)
        .handle(DeleteProductPriceCommand { id })
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

fn parse_product_price_id(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|_| AppError::validation("id harga produk bukan UUID yang valid"))
}

/// `POST /api/v1/catalog/product-uom-conversions` → `201`.
async fn create_product_uom_conversion(
    State(state): State<AppState>,
    Json(req): Json<CreateProductUomConversionRequest>,
) -> Result<(StatusCode, Json<ApiResponse<ProductUomConversionResponse>>), AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let conversion_rate: BigDecimal = req
        .conversion_rate
        .trim()
        .parse()
        .map_err(|_| AppError::validation("tingkat konversi bukan desimal yang valid"))?;
    let length: BigDecimal = if req.length.trim().is_empty() {
        BigDecimal::from(0)
    } else {
        req.length
            .trim()
            .parse()
            .map_err(|_| AppError::validation("panjang bukan desimal yang valid"))?
    };
    let width: BigDecimal = if req.width.trim().is_empty() {
        BigDecimal::from(0)
    } else {
        req.width
            .trim()
            .parse()
            .map_err(|_| AppError::validation("lebar bukan desimal yang valid"))?
    };
    let height: BigDecimal = if req.height.trim().is_empty() {
        BigDecimal::from(0)
    } else {
        req.height
            .trim()
            .parse()
            .map_err(|_| AppError::validation("tinggi bukan desimal yang valid"))?
    };
    let weight: BigDecimal = if req.weight.trim().is_empty() {
        BigDecimal::from(0)
    } else {
        req.weight
            .trim()
            .parse()
            .map_err(|_| AppError::validation("berat bukan desimal yang valid"))?
    };

    let repo = SqlxProductUomConversionRepository::new(state.pool.clone());

    let id = CreateProductUomConversionHandler::new(&repo)
        .handle(CreateProductUomConversionCommand {
            product_id: req.product_id,
            uom_id: req.uom_id,
            conversion_rate,
            barcode: req.barcode,
            length,
            width,
            height,
            weight,
            is_stackable: req.is_stackable,
            max_stack_layer: req.max_stack_layer,
        })
        .await?;

    let conversion = GetProductUomConversionHandler::new(&repo)
        .handle(GetProductUomConversionQuery { id })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(ProductUomConversionResponse::from(
            &conversion,
        ))),
    ))
}

/// `GET /api/v1/catalog/product-uom-conversions` dengan filter + paginasi.
async fn list_product_uom_conversions(
    State(state): State<AppState>,
    Query(params): Query<ListProductUomConversionsParams>,
) -> Result<Json<ApiResponse<Vec<ProductUomConversionResponse>>>, AppError> {
    let repo = SqlxProductUomConversionRepository::new(state.pool.clone());

    let hasil = ListProductUomConversionsHandler::new(&repo)
        .handle(ListProductUomConversionsQuery {
            page: params.page.unwrap_or(1),
            limit: params
                .limit
                .unwrap_or(list_product_uom_conversions::DEFAULT_LIMIT),
            product_id: params.product_id,
            uom_id: params.uom_id,
        })
        .await?;

    let data: Vec<ProductUomConversionResponse> = hasil
        .items
        .iter()
        .map(ProductUomConversionResponse::from)
        .collect();
    let meta = Meta::new(hasil.page, hasil.limit, hasil.total);

    Ok(Json(ApiResponse::with_meta(data, meta)))
}

/// `GET /api/v1/catalog/product-uom-conversions/{id}` → `404` bila tidak ada.
async fn get_product_uom_conversion(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<ProductUomConversionResponse>>, AppError> {
    let id = parse_product_uom_conversion_id(&id)?;
    let repo = SqlxProductUomConversionRepository::new(state.pool.clone());

    let conversion = GetProductUomConversionHandler::new(&repo)
        .handle(GetProductUomConversionQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(ProductUomConversionResponse::from(
        &conversion,
    ))))
}

/// `DELETE /api/v1/catalog/product-uom-conversions/{id}` → `204`.
async fn delete_product_uom_conversion(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = parse_product_uom_conversion_id(&id)?;
    let repo = SqlxProductUomConversionRepository::new(state.pool.clone());

    DeleteProductUomConversionHandler::new(&repo)
        .handle(DeleteProductUomConversionCommand { id })
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

fn parse_product_uom_conversion_id(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw)
        .map_err(|_| AppError::validation("id konversi satuan produk bukan UUID yang valid"))
}

/// `PUT /api/v1/catalog/uoms/{id}` → `200`.
async fn update_uom(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateUomRequest>,
) -> Result<Json<ApiResponse<UomResponse>>, AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let id = parse_uom_id(&id)?;
    let repo = SqlxUomRepository::new(state.pool.clone());

    let uom = UpdateUomHandler::new(&repo)
        .handle(UpdateUomCommand {
            id,
            code: req.code,
            name: req.name,
            abbreviation: req.abbreviation,
            is_active: req.is_active,
        })
        .await?;

    Ok(Json(ApiResponse::ok(UomResponse::from(&uom))))
}

/// `PUT /api/v1/catalog/taxes/{id}` → `200`.
async fn update_tax(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateTaxRequest>,
) -> Result<Json<ApiResponse<TaxResponse>>, AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let rate = req
        .rate
        .parse::<BigDecimal>()
        .map_err(|_| AppError::validation("tarif pajak tidak valid"))?;

    let id = parse_tax_id(&id)?;
    let repo = SqlxTaxRepository::new(state.pool.clone());

    let tax = UpdateTaxHandler::new(&repo)
        .handle(UpdateTaxCommand {
            id,
            code: req.code,
            name: req.name,
            rate,
            is_active: req.is_active,
        })
        .await?;

    Ok(Json(ApiResponse::ok(TaxResponse::from(&tax))))
}

/// `PUT /api/v1/catalog/products/{id}` → `200`.
async fn update_product(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateProductRequest>,
) -> Result<Json<ApiResponse<ProductResponse>>, AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let price = req
        .price
        .parse::<BigDecimal>()
        .map_err(|_| AppError::validation("harga tidak valid"))?;
    let cost_price = req
        .cost_price
        .map(|value| value.parse::<bigdecimal::BigDecimal>())
        .transpose()
        .map_err(|_| AppError::validation("harga pokok tidak valid"))?;

    let id = parse_product_id(&id)?;
    let repo = SqlxProductRepository::new(state.pool.clone());

    let product = UpdateProductHandler::new(&repo)
        .handle(UpdateProductCommand {
            id,
            sku: req.sku,
            name: req.name,
            description: req.description,
            category_id: req.category_id,
            brand_id: req.brand_id,
            price,
            cost_price,
            stock_quantity: req.stock_quantity,
            is_tracked: req.is_tracked,
            is_active: req.is_active,
        })
        .await?;

    Ok(Json(ApiResponse::ok(ProductResponse::from(&product))))
}

/// `PUT /api/v1/catalog/price-lists/{id}` → `200`.
async fn update_price_list(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdatePriceListRequest>,
) -> Result<Json<ApiResponse<PriceListResponse>>, AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let starts_at = parse_optional_timestamp(req.starts_at)?;
    let ends_at = parse_optional_timestamp(req.ends_at)?;

    let id = parse_price_list_id(&id)?;
    let repo = SqlxPriceListRepository::new(state.pool.clone());

    let price_list = UpdatePriceListHandler::new(&repo)
        .handle(UpdatePriceListCommand {
            id,
            name: req.name,
            description: req.description,
            starts_at,
            ends_at,
            is_active: req.is_active,
        })
        .await?;

    Ok(Json(ApiResponse::ok(PriceListResponse::from(&price_list))))
}

/// `PUT /api/v1/catalog/product-prices/{id}` → `200`.
async fn update_product_price(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateProductPriceRequest>,
) -> Result<Json<ApiResponse<ProductPriceResponse>>, AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let markup_pct = req
        .markup_pct
        .parse::<BigDecimal>()
        .map_err(|_| AppError::validation("persentase markup tidak valid"))?;
    let sell_price = req
        .sell_price
        .parse::<BigDecimal>()
        .map_err(|_| AppError::validation("harga jual tidak valid"))?;

    let id = parse_product_price_id(&id)?;
    let repo = SqlxProductPriceRepository::new(state.pool.clone());

    let price = UpdateProductPriceHandler::new(&repo)
        .handle(UpdateProductPriceCommand {
            id,
            price_list_id: req.price_list_id,
            product_id: req.product_id,
            uom_id: req.uom_id,
            markup_pct,
            sell_price,
        })
        .await?;

    Ok(Json(ApiResponse::ok(ProductPriceResponse::from(&price))))
}

/// `PUT /api/v1/catalog/product-compositions/{id}` → `200`.
async fn update_product_composition(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateProductCompositionRequest>,
) -> Result<Json<ApiResponse<ProductCompositionResponse>>, AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let id = parse_product_composition_id(&id)?;
    let repo = SqlxProductCompositionRepository::new(state.pool.clone());

    let composition = UpdateProductCompositionHandler::new(&repo)
        .handle(UpdateProductCompositionCommand {
            id,
            parent_product_id: req.parent_product_id,
            component_product_id: req.component_product_id,
            quantity: req.quantity,
            scrap_percentage: req.scrap_percentage,
            uom_id: req.uom_id,
            work_center_id: req.work_center_id,
        })
        .await?;

    Ok(Json(ApiResponse::ok(ProductCompositionResponse::from(
        &composition,
    ))))
}

/// `PUT /api/v1/catalog/product-uom-conversions/{id}` → `200`.
async fn update_product_uom_conversion(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateProductUomConversionRequest>,
) -> Result<Json<ApiResponse<ProductUomConversionResponse>>, AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let conversion_rate = req
        .conversion_rate
        .parse::<BigDecimal>()
        .map_err(|_| AppError::validation("tingkat konversi tidak valid"))?;
    let length = req
        .length
        .parse::<BigDecimal>()
        .map_err(|_| AppError::validation("panjang tidak valid"))?;
    let width = req
        .width
        .parse::<BigDecimal>()
        .map_err(|_| AppError::validation("lebar tidak valid"))?;
    let height = req
        .height
        .parse::<BigDecimal>()
        .map_err(|_| AppError::validation("tinggi tidak valid"))?;
    let weight = req
        .weight
        .parse::<BigDecimal>()
        .map_err(|_| AppError::validation("berat tidak valid"))?;

    let id = parse_product_uom_conversion_id(&id)?;
    let repo = SqlxProductUomConversionRepository::new(state.pool.clone());

    let conversion = UpdateProductUomConversionHandler::new(&repo)
        .handle(UpdateProductUomConversionCommand {
            id,
            product_id: req.product_id,
            uom_id: req.uom_id,
            conversion_rate,
            barcode: req.barcode,
            length,
            width,
            height,
            weight,
            is_stackable: req.is_stackable,
            max_stack_layer: req.max_stack_layer,
        })
        .await?;

    Ok(Json(ApiResponse::ok(ProductUomConversionResponse::from(
        &conversion,
    ))))
}
