//! Implementasi palsu repository untuk test unit tanpa database.

use std::sync::Mutex;

use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::brand::Brand,     domain::category::Category,
    domain::product::Product,
    domain::tax::Tax,
    domain::uom::Uom,
    ports::brand_repository::BrandRepository,
    ports::category_repository::CategoryRepository,
    ports::product_repository::{ProductFilter, ProductRepository},
    ports::tax_repository::TaxRepository,
    ports::uom_repository::UomRepository,
};

/// Repository in-memory. Cukup untuk menguji handler; bukan untuk produksi.
#[derive(Default)]
pub struct FakeBrandRepository {
    brands: Mutex<Vec<Brand>>,
}

impl FakeBrandRepository {
    /// Membuat repository kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Jumlah baris tersimpan, dipakai assertion test.
    pub fn len(&self) -> usize {
        self.brands.lock().expect("mutex test tidak poison").len()
    }

    /// Benar bila belum ada baris tersimpan.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[async_trait::async_trait]
impl BrandRepository for FakeBrandRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Brand>, AppError> {
        let brands = self.brands.lock().expect("mutex test tidak poison");

        Ok(brands.iter().find(|brand| brand.id == id).cloned())
    }

    async fn find_by_name(&self, name: &str) -> Result<Option<Brand>, AppError> {
        let brands = self.brands.lock().expect("mutex test tidak poison");
        let dicari = name.trim().to_lowercase();

        Ok(brands
            .iter()
            .find(|brand| brand.name.to_lowercase() == dicari)
            .cloned())
    }

    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Brand>, AppError> {
        let brands = self.brands.lock().expect("mutex test tidak poison");

        Ok(brands
            .iter()
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }

    async fn count(&self) -> Result<u64, AppError> {
        let brands = self.brands.lock().expect("mutex test tidak poison");

        Ok(brands.len() as u64)
    }

    async fn create(&self, brand: &Brand) -> Result<(), AppError> {
        self.brands
            .lock()
            .expect("mutex test tidak poison")
            .push(brand.clone());

        Ok(())
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let mut brands = self.brands.lock().expect("mutex test tidak poison");

        match brands.iter_mut().find(|brand| brand.id == id) {
            Some(brand) => {
                brand.is_active = active;
                Ok(())
            }
            None => Err(AppError::not_found("brand tidak ditemukan")),
        }
    }
}

/// Repository in-memory untuk kategori. Cukup untuk menguji handler; bukan
/// untuk produksi.
#[derive(Default)]
pub struct FakeCategoryRepository {
    categories: Mutex<Vec<Category>>,
}

impl FakeCategoryRepository {
    /// Membuat repository kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Jumlah baris tersimpan, dipakai assertion test.
    pub fn len(&self) -> usize {
        self.categories
            .lock()
            .expect("mutex test tidak poison")
            .len()
    }

    /// Benar bila belum ada baris tersimpan.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[async_trait::async_trait]
impl CategoryRepository for FakeCategoryRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Category>, AppError> {
        let categories = self.categories.lock().expect("mutex test tidak poison");

        Ok(categories.iter().find(|item| item.id == id).cloned())
    }

    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Category>, AppError> {
        let categories = self.categories.lock().expect("mutex test tidak poison");

        Ok(categories
            .iter()
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }

    async fn count(&self) -> Result<u64, AppError> {
        let categories = self.categories.lock().expect("mutex test tidak poison");

        Ok(categories.len() as u64)
    }

    async fn create(&self, category: &Category) -> Result<(), AppError> {
        self.categories
            .lock()
            .expect("mutex test tidak poison")
            .push(category.clone());

        Ok(())
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let mut categories = self.categories.lock().expect("mutex test tidak poison");

        match categories.iter_mut().find(|item| item.id == id) {
            Some(category) => {
                category.is_active = active;
                Ok(())
            }
            None => Err(AppError::not_found("kategori tidak ditemukan")),
        }
    }
}

/// Repository in-memory untuk satuan. Cukup untuk menguji handler; bukan
/// untuk produksi.
#[derive(Default)]
pub struct FakeUomRepository {
    uoms: Mutex<Vec<Uom>>,
}

impl FakeUomRepository {
    /// Membuat repository kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Jumlah baris tersimpan, dipakai assertion test.
    pub fn len(&self) -> usize {
        self.uoms.lock().expect("mutex test tidak poison").len()
    }

    /// Benar bila belum ada baris tersimpan.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[async_trait::async_trait]
impl UomRepository for FakeUomRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Uom>, AppError> {
        let uoms = self.uoms.lock().expect("mutex test tidak poison");

        Ok(uoms.iter().find(|item| item.id == id).cloned())
    }

    async fn find_by_code(&self, code: &str) -> Result<Option<Uom>, AppError> {
        let uoms = self.uoms.lock().expect("mutex test tidak poison");
        let dicari = code.trim().to_lowercase();

        Ok(uoms
            .iter()
            .find(|item| item.code.to_lowercase() == dicari)
            .cloned())
    }

    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Uom>, AppError> {
        let uoms = self.uoms.lock().expect("mutex test tidak poison");

        Ok(uoms
            .iter()
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }

    async fn count(&self) -> Result<u64, AppError> {
        let uoms = self.uoms.lock().expect("mutex test tidak poison");

        Ok(uoms.len() as u64)
    }

    async fn create(&self, uom: &Uom) -> Result<(), AppError> {
        self.uoms
            .lock()
            .expect("mutex test tidak poison")
            .push(uom.clone());

        Ok(())
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let mut uoms = self.uoms.lock().expect("mutex test tidak poison");

        match uoms.iter_mut().find(|item| item.id == id) {
            Some(uom) => {
                uom.is_active = active;
                Ok(())
            }
            None => Err(AppError::not_found("satuan tidak ditemukan")),
        }
    }
}


/// Repository in-memory untuk pajak. Cukup untuk menguji handler; bukan
/// untuk produksi.
#[derive(Default)]
pub struct FakeTaxRepository {
    taxes: Mutex<Vec<Tax>>,
}

impl FakeTaxRepository {
    /// Membuat repository kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Jumlah baris tersimpan, dipakai assertion test.
    pub fn len(&self) -> usize {
        self.taxes.lock().expect("mutex test tidak poison").len()
    }

    /// Benar bila belum ada baris tersimpan.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[async_trait::async_trait]
impl TaxRepository for FakeTaxRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Tax>, AppError> {
        let taxes = self.taxes.lock().expect("mutex test tidak poison");

        Ok(taxes.iter().find(|item| item.id == id).cloned())
    }

    async fn find_by_code(&self, code: &str) -> Result<Option<Tax>, AppError> {
        let taxes = self.taxes.lock().expect("mutex test tidak poison");
        let dicari = code.trim().to_lowercase();

        Ok(taxes
            .iter()
            .find(|item| item.code.to_lowercase() == dicari)
            .cloned())
    }

    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Tax>, AppError> {
        let taxes = self.taxes.lock().expect("mutex test tidak poison");

        Ok(taxes
            .iter()
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }

    async fn count(&self) -> Result<u64, AppError> {
        let taxes = self.taxes.lock().expect("mutex test tidak poison");

        Ok(taxes.len() as u64)
    }

    async fn create(&self, tax: &Tax) -> Result<(), AppError> {
        self.taxes
            .lock()
            .expect("mutex test tidak poison")
            .push(tax.clone());

        Ok(())
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let mut taxes = self.taxes.lock().expect("mutex test tidak poison");

        match taxes.iter_mut().find(|item| item.id == id) {
            Some(tax) => {
                tax.is_active = active;
                Ok(())
            }
            None => Err(AppError::not_found("pajak tidak ditemukan")),
        }
    }
}


/// Repository in-memory untuk produk. Cukup untuk menguji handler; bukan
/// untuk produksi.
#[derive(Default)]
pub struct FakeProductRepository {
    products: Mutex<Vec<Product>>,
}

impl FakeProductRepository {
    /// Membuat repository kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Jumlah baris tersimpan, dipakai assertion test.
    pub fn len(&self) -> usize {
        self.products.lock().expect("mutex test tidak poison").len()
    }

    /// Benar bila belum ada baris tersimpan.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn cocok(product: &Product, filter: &ProductFilter) -> bool {
        if let Some(category_id) = filter.category_id
            && product.category_id != Some(category_id)
        {
            return false;
        }
        if let Some(brand_id) = filter.brand_id
            && product.brand_id != Some(brand_id)
        {
            return false;
        }
        if let Some(is_active) = filter.is_active
            && product.is_active != is_active
        {
            return false;
        }
        if let Some(search) = &filter.search {
            let kata = search.trim().to_lowercase();
            if !kata.is_empty()
                && !product.sku.to_lowercase().starts_with(&kata)
                && !product.name.to_lowercase().starts_with(&kata)
            {
                return false;
            }
        }
        true
    }
}

#[async_trait::async_trait]
impl ProductRepository for FakeProductRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Product>, AppError> {
        let products = self.products.lock().expect("mutex test tidak poison");

        Ok(products.iter().find(|item| item.id == id).cloned())
    }

    async fn find_by_sku(&self, sku: &str) -> Result<Option<Product>, AppError> {
        let products = self.products.lock().expect("mutex test tidak poison");
        let dicari = sku.trim().to_lowercase();

        Ok(products
            .iter()
            .find(|item| item.sku.to_lowercase() == dicari)
            .cloned())
    }

    async fn list(
        &self,
        filter: &ProductFilter,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Product>, AppError> {
        let products = self.products.lock().expect("mutex test tidak poison");

        Ok(products
            .iter()
            .filter(|item| Self::cocok(item, filter))
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }

    async fn count(&self, filter: &ProductFilter) -> Result<u64, AppError> {
        let products = self.products.lock().expect("mutex test tidak poison");

        Ok(products
            .iter()
            .filter(|item| Self::cocok(item, filter))
            .count() as u64)
    }

    async fn create(&self, product: &Product) -> Result<(), AppError> {
        self.products
            .lock()
            .expect("mutex test tidak poison")
            .push(product.clone());

        Ok(())
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let mut products = self.products.lock().expect("mutex test tidak poison");

        match products.iter_mut().find(|item| item.id == id) {
            Some(product) => {
                product.is_active = active;
                Ok(())
            }
            None => Err(AppError::not_found("produk tidak ditemukan")),
        }
    }
}
