//! DTO HTTP brand. Terpisah dari entity domain (`rules.md` 11.4).

use bigdecimal::BigDecimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::domain::brand::Brand;
use crate::domain::category::Category;
use crate::domain::price_list::PriceList;
use crate::domain::price_list_item::PriceListItem;
use crate::domain::product::Product;
use crate::domain::product_composition::ProductComposition;
use crate::domain::product_price::ProductPrice;
use crate::domain::product_uom_conversion::ProductUomConversion;
use crate::domain::tax::Tax;
use crate::domain::uom::Uom;

/// Body `POST /api/v1/catalog/brands`.
#[derive(Debug, Deserialize, Validate)]
pub struct CreateBrandRequest {
    #[validate(length(
        min = 1,
        max = 255,
        message = "nama brand wajib diisi, maksimal 255 karakter"
    ))]
    pub name: String,
    #[validate(length(max = 5000, message = "deskripsi maksimal 5000 karakter"))]
    pub description: Option<String>,
}

/// Query string `GET /api/v1/catalog/brands`.
#[derive(Debug, Deserialize)]
pub struct ListBrandsParams {
    pub page: Option<u32>,
    pub limit: Option<u32>,
}

/// Bentuk brand di response. Waktu dikirim sebagai string RFC 3339 (UTC).
#[derive(Debug, Serialize)]
pub struct BrandResponse {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&Brand> for BrandResponse {
    fn from(brand: &Brand) -> Self {
        Self {
            id: brand.id,
            name: brand.name.clone(),
            description: brand.description.clone(),
            is_active: brand.is_active,
            created_at: brand.created_at.to_string(),
            updated_at: brand.updated_at.to_string(),
        }
    }
}

/// Body `POST /api/v1/catalog/categories`.
#[derive(Debug, Deserialize, Validate)]
pub struct CreateCategoryRequest {
    #[validate(length(
        min = 1,
        max = 255,
        message = "nama kategori wajib diisi, maksimal 255 karakter"
    ))]
    pub name: String,
    #[validate(length(max = 5000, message = "deskripsi maksimal 5000 karakter"))]
    pub description: Option<String>,
    pub parent_id: Option<Uuid>,
    pub sort_order: Option<i32>,
}

/// Query string `GET /api/v1/catalog/categories`.
#[derive(Debug, Deserialize)]
pub struct ListCategoriesParams {
    pub page: Option<u32>,
    pub limit: Option<u32>,
}

/// Bentuk kategori di response.
#[derive(Debug, Serialize)]
pub struct CategoryResponse {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub parent_id: Option<Uuid>,
    pub is_active: bool,
    pub sort_order: i32,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&Category> for CategoryResponse {
    fn from(category: &Category) -> Self {
        Self {
            id: category.id,
            name: category.name.clone(),
            description: category.description.clone(),
            parent_id: category.parent_id,
            is_active: category.is_active,
            sort_order: category.sort_order,
            created_at: category.created_at.to_string(),
            updated_at: category.updated_at.to_string(),
        }
    }
}

/// Body `POST /api/v1/catalog/uoms`.
#[derive(Debug, Deserialize, Validate)]
pub struct CreateUomRequest {
    #[validate(length(
        min = 1,
        max = 50,
        message = "kode satuan wajib diisi, maksimal 50 karakter"
    ))]
    pub code: String,
    #[validate(length(
        min = 1,
        max = 100,
        message = "nama satuan wajib diisi, maksimal 100 karakter"
    ))]
    pub name: String,
    #[validate(length(max = 20, message = "singkatan maksimal 20 karakter"))]
    pub abbreviation: Option<String>,
}

/// Query string `GET /api/v1/catalog/uoms`.
#[derive(Debug, Deserialize)]
pub struct ListUomsParams {
    pub page: Option<u32>,
    pub limit: Option<u32>,
}

/// Bentuk satuan di response.
#[derive(Debug, Serialize)]
pub struct UomResponse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub abbreviation: Option<String>,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&Uom> for UomResponse {
    fn from(uom: &Uom) -> Self {
        Self {
            id: uom.id,
            code: uom.code.clone(),
            name: uom.name.clone(),
            abbreviation: uom.abbreviation.clone(),
            is_active: uom.is_active,
            created_at: uom.created_at.to_string(),
            updated_at: uom.updated_at.to_string(),
        }
    }
}

/// Body `POST /api/v1/catalog/taxes`.
#[derive(Debug, Deserialize, Validate)]
pub struct CreateTaxRequest {
    #[validate(length(
        min = 1,
        max = 50,
        message = "kode pajak wajib diisi, maksimal 50 karakter"
    ))]
    pub code: String,
    #[validate(length(
        min = 1,
        max = 255,
        message = "nama pajak wajib diisi, maksimal 255 karakter"
    ))]
    pub name: String,
    /// Tarif dikirim sebagai string agar presisi tidak hilang, mis. "11.00".
    #[validate(length(min = 1, max = 20, message = "tarif pajak wajib diisi"))]
    pub rate: String,
}

/// Query string `GET /api/v1/catalog/taxes`.
#[derive(Debug, Deserialize)]
pub struct ListTaxesParams {
    pub page: Option<u32>,
    pub limit: Option<u32>,
}

/// Bentuk pajak di response.
#[derive(Debug, Serialize)]
pub struct TaxResponse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub rate: String,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&Tax> for TaxResponse {
    fn from(tax: &Tax) -> Self {
        Self {
            id: tax.id,
            code: tax.code.clone(),
            name: tax.name.clone(),
            rate: tax.rate.to_string(),
            is_active: tax.is_active,
            created_at: tax.created_at.to_string(),
            updated_at: tax.updated_at.to_string(),
        }
    }
}

/// Body `POST /api/v1/catalog/products`.
#[derive(Debug, Deserialize, Validate)]
pub struct CreateProductRequest {
    #[validate(length(min = 1, max = 100, message = "SKU wajib diisi, maksimal 100 karakter"))]
    pub sku: String,
    #[validate(length(
        min = 1,
        max = 255,
        message = "nama produk wajib diisi, maksimal 255 karakter"
    ))]
    pub name: String,
    pub description: Option<String>,
    pub category_id: Option<Uuid>,
    pub brand_id: Option<Uuid>,
    /// Harga dikirim sebagai string agar presisi tidak hilang, mis. "12500.50".
    #[validate(length(min = 1, max = 40, message = "harga wajib diisi"))]
    pub price: String,
    /// Harga pokok (opsional) sebagai string.
    pub cost_price: Option<String>,
    #[serde(default)]
    pub stock_quantity: Option<i32>,
    #[serde(default = "default_true")]
    pub is_tracked: bool,
}

fn default_true() -> bool {
    true
}

/// Query string `GET /api/v1/catalog/products`.
#[derive(Debug, Deserialize)]
pub struct ListProductsParams {
    pub page: Option<u32>,
    pub limit: Option<u32>,
    pub category_id: Option<Uuid>,
    pub brand_id: Option<Uuid>,
    pub is_active: Option<bool>,
    pub search: Option<String>,
}

/// Bentuk produk di response.
#[derive(Debug, Serialize)]
pub struct ProductResponse {
    pub id: Uuid,
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    pub category_id: Option<Uuid>,
    pub brand_id: Option<Uuid>,
    pub price: String,
    pub cost_price: Option<String>,
    pub stock_quantity: i32,
    pub is_active: bool,
    pub is_tracked: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&Product> for ProductResponse {
    fn from(product: &Product) -> Self {
        Self {
            id: product.id,
            sku: product.sku.clone(),
            name: product.name.clone(),
            description: product.description.clone(),
            category_id: product.category_id,
            brand_id: product.brand_id,
            price: product.price.to_string(),
            cost_price: product.cost_price.as_ref().map(ToString::to_string),
            stock_quantity: product.stock_quantity,
            is_active: product.is_active,
            is_tracked: product.is_tracked,
            created_at: product.created_at.to_string(),
            updated_at: product.updated_at.to_string(),
        }
    }
}

/// Body `POST /api/v1/catalog/price-lists`.
#[derive(Debug, Deserialize, Validate)]
pub struct CreatePriceListRequest {
    #[validate(length(
        min = 1,
        max = 255,
        message = "nama daftar harga wajib diisi, maksimal 255 karakter"
    ))]
    pub name: String,
    pub description: Option<String>,
    pub starts_at: Option<String>,
    pub ends_at: Option<String>,
}

/// Query string `GET /api/v1/catalog/price-lists`.
#[derive(Debug, Deserialize)]
pub struct ListPriceListsParams {
    pub page: Option<u32>,
    pub limit: Option<u32>,
    pub is_active: Option<bool>,
}

/// Bentuk daftar harga di response.
#[derive(Debug, Serialize)]
pub struct PriceListResponse {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub starts_at: Option<String>,
    pub ends_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&PriceList> for PriceListResponse {
    fn from(price_list: &PriceList) -> Self {
        Self {
            id: price_list.id,
            name: price_list.name.clone(),
            description: price_list.description.clone(),
            is_active: price_list.is_active,
            starts_at: price_list.starts_at.map(|value| value.to_string()),
            ends_at: price_list.ends_at.map(|value| value.to_string()),
            created_at: price_list.created_at.to_string(),
            updated_at: price_list.updated_at.to_string(),
        }
    }
}

/// Body `POST /api/v1/catalog/price-list-items`.
#[derive(Debug, Deserialize, Validate)]
pub struct CreatePriceListItemRequest {
    pub price_list_id: Uuid,
    pub product_id: Uuid,
    #[validate(length(min = 1, max = 40, message = "harga wajib diisi"))]
    pub price: String,
    pub valid_from: Option<String>,
    pub valid_until: Option<String>,
}

/// Query string `GET /api/v1/catalog/price-list-items`.
#[derive(Debug, Deserialize)]
pub struct ListPriceListItemsParams {
    pub page: Option<u32>,
    pub limit: Option<u32>,
    pub price_list_id: Option<Uuid>,
    pub product_id: Option<Uuid>,
}

/// Bentuk item harga di response.
#[derive(Debug, Serialize)]
pub struct PriceListItemResponse {
    pub id: Uuid,
    pub price_list_id: Uuid,
    pub product_id: Uuid,
    pub price: String,
    pub valid_from: Option<String>,
    pub valid_until: Option<String>,
    pub created_at: String,
}

impl From<&PriceListItem> for PriceListItemResponse {
    fn from(item: &PriceListItem) -> Self {
        Self {
            id: item.id,
            price_list_id: item.price_list_id,
            product_id: item.product_id,
            price: item.price.to_string(),
            valid_from: item.valid_from.map(|value| value.to_string()),
            valid_until: item.valid_until.map(|value| value.to_string()),
            created_at: item.created_at.to_string(),
        }
    }
}

/// Body `POST /api/v1/catalog/product-compositions`.
#[derive(Debug, Deserialize, Validate)]
pub struct CreateProductCompositionRequest {
    #[serde(alias = "product_id")]
    pub parent_product_id: Uuid,
    pub component_product_id: Uuid,
    #[serde(default = "default_decimal_one")]
    pub quantity: BigDecimal,
    #[serde(default = "default_decimal_zero")]
    pub scrap_percentage: BigDecimal,
    pub uom_id: Uuid,
    pub work_center_id: Option<Uuid>,
}

fn default_decimal_one() -> BigDecimal {
    BigDecimal::from(1)
}

fn default_decimal_zero() -> BigDecimal {
    BigDecimal::from(0)
}

/// Query string `GET /api/v1/catalog/product-compositions`.
#[derive(Debug, Deserialize)]
pub struct ListProductCompositionsParams {
    pub page: Option<u32>,
    pub limit: Option<u32>,
    #[serde(alias = "product_id")]
    pub parent_product_id: Option<Uuid>,
    pub component_product_id: Option<Uuid>,
}

/// Bentuk komposisi produk di response.
#[derive(Debug, Serialize)]
pub struct ProductCompositionResponse {
    pub id: Uuid,
    pub parent_product_id: Uuid,
    pub component_product_id: Uuid,
    pub quantity: String,
    pub scrap_percentage: String,
    pub uom_id: Uuid,
    pub work_center_id: Option<Uuid>,
    pub created_at: String,
}

impl From<&ProductComposition> for ProductCompositionResponse {
    fn from(composition: &ProductComposition) -> Self {
        Self {
            id: composition.id,
            parent_product_id: composition.parent_product_id,
            component_product_id: composition.component_product_id,
            quantity: composition.quantity.to_string(),
            scrap_percentage: composition.scrap_percentage.to_string(),
            uom_id: composition.uom_id,
            work_center_id: composition.work_center_id,
            created_at: composition.created_at.to_string(),
        }
    }
}

/// Body `POST /api/v1/catalog/product-prices`.
#[derive(Debug, Deserialize, Validate)]
pub struct CreateProductPriceRequest {
    pub price_list_id: Uuid,
    pub product_id: Uuid,
    pub uom_id: Uuid,
    #[serde(default)]
    pub markup_pct: String,
    #[validate(length(min = 1, max = 40, message = "harga jual wajib diisi"))]
    pub sell_price: String,
}

/// Query string `GET /api/v1/catalog/product-prices`.
#[derive(Debug, Deserialize)]
pub struct ListProductPricesParams {
    pub page: Option<u32>,
    pub limit: Option<u32>,
    pub price_list_id: Option<Uuid>,
    pub product_id: Option<Uuid>,
    pub uom_id: Option<Uuid>,
}

/// Bentuk harga produk di response.
#[derive(Debug, Serialize)]
pub struct ProductPriceResponse {
    pub id: Uuid,
    pub price_list_id: Uuid,
    pub product_id: Uuid,
    pub uom_id: Uuid,
    pub markup_pct: String,
    pub sell_price: String,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&ProductPrice> for ProductPriceResponse {
    fn from(price: &ProductPrice) -> Self {
        Self {
            id: price.id,
            price_list_id: price.price_list_id,
            product_id: price.product_id,
            uom_id: price.uom_id,
            markup_pct: price.markup_pct.to_string(),
            sell_price: price.sell_price.to_string(),
            created_at: price.created_at.to_string(),
            updated_at: price.updated_at.to_string(),
        }
    }
}

/// Body `POST /api/v1/catalog/product-uom-conversions`.
#[derive(Debug, Deserialize, Validate)]
pub struct CreateProductUomConversionRequest {
    pub product_id: Uuid,
    pub uom_id: Uuid,
    #[validate(length(min = 1, max = 40, message = "tingkat konversi wajib diisi"))]
    pub conversion_rate: String,
    pub barcode: Option<String>,
    #[serde(default)]
    pub length: String,
    #[serde(default)]
    pub width: String,
    #[serde(default)]
    pub height: String,
    #[serde(default)]
    pub weight: String,
    #[serde(default)]
    pub is_stackable: bool,
    #[serde(default)]
    pub max_stack_layer: i32,
}

/// Query string `GET /api/v1/catalog/product-uom-conversions`.
#[derive(Debug, Deserialize)]
pub struct ListProductUomConversionsParams {
    pub page: Option<u32>,
    pub limit: Option<u32>,
    pub product_id: Option<Uuid>,
    pub uom_id: Option<Uuid>,
}

/// Bentuk konversi satuan produk di response.
#[derive(Debug, Serialize)]
pub struct ProductUomConversionResponse {
    pub id: Uuid,
    pub product_id: Uuid,
    pub uom_id: Uuid,
    pub conversion_rate: String,
    pub barcode: Option<String>,
    pub length: String,
    pub width: String,
    pub height: String,
    pub weight: String,
    pub is_stackable: bool,
    pub max_stack_layer: i32,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&ProductUomConversion> for ProductUomConversionResponse {
    fn from(conversion: &ProductUomConversion) -> Self {
        Self {
            id: conversion.id,
            product_id: conversion.product_id,
            uom_id: conversion.uom_id,
            conversion_rate: conversion.conversion_rate.to_string(),
            barcode: conversion.barcode.clone(),
            length: conversion.length.to_string(),
            width: conversion.width.to_string(),
            height: conversion.height.to_string(),
            weight: conversion.weight.to_string(),
            is_stackable: conversion.is_stackable,
            max_stack_layer: conversion.max_stack_layer,
            created_at: conversion.created_at.to_string(),
            updated_at: conversion.updated_at.to_string(),
        }
    }
}

/// Body `PUT /api/v1/catalog/brands/{id}`.
#[derive(Debug, Deserialize, Validate)]
pub struct UpdateBrandRequest {
    #[validate(length(
        min = 1,
        max = 255,
        message = "nama brand wajib diisi, maksimal 255 karakter"
    ))]
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
}

/// Body `PUT /api/v1/catalog/categories/{id}`.
#[derive(Debug, Deserialize, Validate)]
pub struct UpdateCategoryRequest {
    #[validate(length(
        min = 1,
        max = 255,
        message = "nama kategori wajib diisi, maksimal 255 karakter"
    ))]
    pub name: String,
    pub description: Option<String>,
    pub parent_id: Option<Uuid>,
    pub sort_order: i32,
    pub is_active: bool,
}

/// Body `PUT /api/v1/catalog/taxes/{id}`.
#[derive(Debug, Deserialize, Validate)]
pub struct UpdateTaxRequest {
    #[validate(length(
        min = 1,
        max = 50,
        message = "kode pajak wajib diisi, maksimal 50 karakter"
    ))]
    pub code: String,
    #[validate(length(
        min = 1,
        max = 255,
        message = "nama pajak wajib diisi, maksimal 255 karakter"
    ))]
    pub name: String,
    pub rate: String,
    pub is_active: bool,
}

/// Body `PUT /api/v1/catalog/uoms/{id}`.
#[derive(Debug, Deserialize, Validate)]
pub struct UpdateUomRequest {
    #[validate(length(
        min = 1,
        max = 50,
        message = "kode satuan wajib diisi, maksimal 50 karakter"
    ))]
    pub code: String,
    #[validate(length(
        min = 1,
        max = 100,
        message = "nama satuan wajib diisi, maksimal 100 karakter"
    ))]
    pub name: String,
    pub abbreviation: Option<String>,
    pub is_active: bool,
}

/// Body `PUT /api/v1/catalog/products/{id}`.
#[derive(Debug, Deserialize, Validate)]
pub struct UpdateProductRequest {
    #[validate(length(min = 1, max = 100, message = "SKU wajib diisi, maksimal 100 karakter"))]
    pub sku: String,
    #[validate(length(
        min = 1,
        max = 255,
        message = "nama produk wajib diisi, maksimal 255 karakter"
    ))]
    pub name: String,
    pub description: Option<String>,
    pub category_id: Option<Uuid>,
    pub brand_id: Option<Uuid>,
    pub price: String,
    pub cost_price: Option<String>,
    pub stock_quantity: i32,
    pub is_tracked: bool,
    pub is_active: bool,
}

/// Body `PUT /api/v1/catalog/price-lists/{id}`.
#[derive(Debug, Deserialize, Validate)]
pub struct UpdatePriceListRequest {
    #[validate(length(
        min = 1,
        max = 255,
        message = "nama daftar harga wajib diisi, maksimal 255 karakter"
    ))]
    pub name: String,
    pub description: Option<String>,
    pub starts_at: Option<String>,
    pub ends_at: Option<String>,
    pub is_active: bool,
}

/// Body `PUT /api/v1/catalog/product-prices/{id}`.
#[derive(Debug, Deserialize, Validate)]
pub struct UpdateProductPriceRequest {
    pub price_list_id: Uuid,
    pub product_id: Uuid,
    pub uom_id: Uuid,
    pub markup_pct: String,
    pub sell_price: String,
}

/// Body `PUT /api/v1/catalog/product-compositions/{id}`.
#[derive(Debug, Deserialize, Validate)]
pub struct UpdateProductCompositionRequest {
    #[serde(alias = "product_id")]
    pub parent_product_id: Uuid,
    pub component_product_id: Uuid,
    #[serde(default = "default_decimal_one")]
    pub quantity: BigDecimal,
    #[serde(default = "default_decimal_zero")]
    pub scrap_percentage: BigDecimal,
    pub uom_id: Uuid,
    pub work_center_id: Option<Uuid>,
}

/// Body `PUT /api/v1/catalog/product-uom-conversions/{id}`.
#[derive(Debug, Deserialize, Validate)]
pub struct UpdateProductUomConversionRequest {
    pub product_id: Uuid,
    pub uom_id: Uuid,
    pub conversion_rate: String,
    pub barcode: Option<String>,
    pub length: String,
    pub width: String,
    pub height: String,
    pub weight: String,
    pub is_stackable: bool,
    pub max_stack_layer: i32,
}
