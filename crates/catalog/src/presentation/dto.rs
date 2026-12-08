//! DTO HTTP brand. Terpisah dari entity domain (`rules.md` 11.4).

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::domain::brand::Brand;
use crate::domain::category::Category;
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
    #[validate(length(min = 1, max = 50, message = "kode pajak wajib diisi, maksimal 50 karakter"))]
    pub code: String,
    #[validate(length(min = 1, max = 255, message = "nama pajak wajib diisi, maksimal 255 karakter"))]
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
