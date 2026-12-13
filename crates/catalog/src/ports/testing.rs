//! Implementasi palsu repository untuk test unit tanpa database.

use std::sync::Mutex;

use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::brand::Brand,
    domain::category::Category,
    domain::price_list::PriceList,
    domain::price_list_item::PriceListItem,
    domain::product::Product,
    domain::product_composition::ProductComposition,
    domain::product_price::ProductPrice,
    domain::product_uom_conversion::ProductUomConversion,
    domain::tax::Tax,
    domain::uom::Uom,
    ports::brand_repository::BrandRepository,
    ports::category_repository::CategoryRepository,
    ports::price_list_item_repository::PriceListItemRepository,
    ports::price_list_repository::PriceListRepository,
    ports::product_composition_repository::ProductCompositionRepository,
    ports::product_price_repository::ProductPriceRepository,
    ports::product_repository::{ProductFilter, ProductRepository},
    ports::product_uom_conversion_repository::ProductUomConversionRepository,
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

    async fn update(&self, brand: &Brand) -> Result<(), AppError> {
        let mut brands = self.brands.lock().expect("mutex test tidak poison");

        match brands.iter_mut().find(|item| item.id == brand.id) {
            Some(existing) => {
                *existing = brand.clone();
                Ok(())
            }
            None => Err(AppError::not_found("brand tidak ditemukan")),
        }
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

    async fn update(&self, category: &Category) -> Result<(), AppError> {
        let mut categories = self.categories.lock().expect("mutex test tidak poison");

        match categories.iter_mut().find(|item| item.id == category.id) {
            Some(existing) => {
                *existing = category.clone();
                Ok(())
            }
            None => Err(AppError::not_found("kategori tidak ditemukan")),
        }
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

    async fn update(&self, uom: &Uom) -> Result<(), AppError> {
        let mut uoms = self.uoms.lock().expect("mutex test tidak poison");

        match uoms.iter_mut().find(|item| item.id == uom.id) {
            Some(existing) => {
                *existing = uom.clone();
                Ok(())
            }
            None => Err(AppError::not_found("satuan tidak ditemukan")),
        }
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

    async fn update(&self, tax: &Tax) -> Result<(), AppError> {
        let mut taxes = self.taxes.lock().expect("mutex test tidak poison");

        match taxes.iter_mut().find(|item| item.id == tax.id) {
            Some(existing) => {
                *existing = tax.clone();
                Ok(())
            }
            None => Err(AppError::not_found("pajak tidak ditemukan")),
        }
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

    async fn update(&self, product: &Product) -> Result<(), AppError> {
        let mut products = self.products.lock().expect("mutex test tidak poison");

        match products.iter_mut().find(|item| item.id == product.id) {
            Some(existing) => {
                *existing = product.clone();
                Ok(())
            }
            None => Err(AppError::not_found("produk tidak ditemukan")),
        }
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

/// Repository in-memory untuk daftar harga.
#[derive(Default)]
pub struct FakePriceListRepository {
    price_lists: Mutex<Vec<PriceList>>,
}

impl FakePriceListRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.price_lists
            .lock()
            .expect("mutex test tidak poison")
            .len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[async_trait::async_trait]
impl PriceListRepository for FakePriceListRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PriceList>, AppError> {
        let price_lists = self.price_lists.lock().expect("mutex test tidak poison");
        Ok(price_lists.iter().find(|item| item.id == id).cloned())
    }

    async fn list(
        &self,
        is_active: Option<bool>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<PriceList>, AppError> {
        let price_lists = self.price_lists.lock().expect("mutex test tidak poison");
        Ok(price_lists
            .iter()
            .filter(|item| is_active.is_none_or(|active| item.is_active == active))
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }

    async fn count(&self, is_active: Option<bool>) -> Result<u64, AppError> {
        let price_lists = self.price_lists.lock().expect("mutex test tidak poison");
        Ok(price_lists
            .iter()
            .filter(|item| is_active.is_none_or(|active| item.is_active == active))
            .count() as u64)
    }

    async fn create(&self, price_list: &PriceList) -> Result<(), AppError> {
        self.price_lists
            .lock()
            .expect("mutex test tidak poison")
            .push(price_list.clone());

        Ok(())
    }

    async fn update(&self, price_list: &PriceList) -> Result<(), AppError> {
        let mut price_lists = self.price_lists.lock().expect("mutex test tidak poison");

        match price_lists.iter_mut().find(|item| item.id == price_list.id) {
            Some(existing) => {
                *existing = price_list.clone();
                Ok(())
            }
            None => Err(AppError::not_found("daftar harga tidak ditemukan")),
        }
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let mut price_lists = self.price_lists.lock().expect("mutex test tidak poison");
        match price_lists.iter_mut().find(|item| item.id == id) {
            Some(price_list) => {
                price_list.is_active = active;
                Ok(())
            }
            None => Err(AppError::not_found("daftar harga tidak ditemukan")),
        }
    }
}

/// Repository in-memory untuk item harga.
#[derive(Default)]
pub struct FakePriceListItemRepository {
    items: Mutex<Vec<PriceListItem>>,
}

impl FakePriceListItemRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.items.lock().expect("mutex test tidak poison").len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[async_trait::async_trait]
impl PriceListItemRepository for FakePriceListItemRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PriceListItem>, AppError> {
        let items = self.items.lock().expect("mutex test tidak poison");
        Ok(items.iter().find(|item| item.id == id).cloned())
    }

    async fn list(
        &self,
        price_list_id: Option<Uuid>,
        product_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<PriceListItem>, AppError> {
        let items = self.items.lock().expect("mutex test tidak poison");
        Ok(items
            .iter()
            .filter(|item| {
                price_list_id.is_none_or(|id| item.price_list_id == id)
                    && product_id.is_none_or(|id| item.product_id == id)
            })
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }

    async fn count(
        &self,
        price_list_id: Option<Uuid>,
        product_id: Option<Uuid>,
    ) -> Result<u64, AppError> {
        let items = self.items.lock().expect("mutex test tidak poison");
        Ok(items
            .iter()
            .filter(|item| {
                price_list_id.is_none_or(|id| item.price_list_id == id)
                    && product_id.is_none_or(|id| item.product_id == id)
            })
            .count() as u64)
    }

    async fn create(&self, item: &PriceListItem) -> Result<(), AppError> {
        self.items
            .lock()
            .expect("mutex test tidak poison")
            .push(item.clone());
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let mut items = self.items.lock().expect("mutex test tidak poison");
        let before = items.len();
        items.retain(|item| item.id != id);
        if items.len() == before {
            return Err(AppError::not_found("item harga tidak ditemukan"));
        }
        Ok(())
    }
}

/// Repository in-memory untuk komposisi produk (BOM).
#[derive(Default)]
pub struct FakeProductCompositionRepository {
    compositions: Mutex<Vec<ProductComposition>>,
}

impl FakeProductCompositionRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.compositions
            .lock()
            .expect("mutex test tidak poison")
            .len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[async_trait::async_trait]
impl ProductCompositionRepository for FakeProductCompositionRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ProductComposition>, AppError> {
        let compositions = self.compositions.lock().expect("mutex test tidak poison");
        Ok(compositions.iter().find(|item| item.id == id).cloned())
    }

    async fn list(
        &self,
        parent_product_id: Option<Uuid>,
        component_product_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<ProductComposition>, AppError> {
        let compositions = self.compositions.lock().expect("mutex test tidak poison");
        Ok(compositions
            .iter()
            .filter(|item| {
                parent_product_id.is_none_or(|id| item.parent_product_id == id)
                    && component_product_id.is_none_or(|id| item.component_product_id == id)
            })
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }

    async fn count(
        &self,
        parent_product_id: Option<Uuid>,
        component_product_id: Option<Uuid>,
    ) -> Result<u64, AppError> {
        let compositions = self.compositions.lock().expect("mutex test tidak poison");
        Ok(compositions
            .iter()
            .filter(|item| {
                parent_product_id.is_none_or(|id| item.parent_product_id == id)
                    && component_product_id.is_none_or(|id| item.component_product_id == id)
            })
            .count() as u64)
    }

    async fn create(&self, composition: &ProductComposition) -> Result<(), AppError> {
        self.compositions
            .lock()
            .expect("mutex test tidak poison")
            .push(composition.clone());
        Ok(())
    }

    async fn update(&self, composition: &ProductComposition) -> Result<(), AppError> {
        let mut compositions = self.compositions.lock().expect("mutex test tidak poison");

        match compositions
            .iter_mut()
            .find(|item| item.id == composition.id)
        {
            Some(existing) => {
                *existing = composition.clone();
                Ok(())
            }
            None => Err(AppError::not_found("komposisi produk tidak ditemukan")),
        }
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let mut compositions = self.compositions.lock().expect("mutex test tidak poison");
        let before = compositions.len();
        compositions.retain(|item| item.id != id);
        if compositions.len() == before {
            return Err(AppError::not_found("komposisi produk tidak ditemukan"));
        }
        Ok(())
    }
}

/// Repository in-memory untuk harga produk.
#[derive(Default)]
pub struct FakeProductPriceRepository {
    prices: Mutex<Vec<ProductPrice>>,
}

impl FakeProductPriceRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.prices.lock().expect("mutex test tidak poison").len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[async_trait::async_trait]
impl ProductPriceRepository for FakeProductPriceRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ProductPrice>, AppError> {
        let prices = self.prices.lock().expect("mutex test tidak poison");
        Ok(prices.iter().find(|item| item.id == id).cloned())
    }

    async fn list(
        &self,
        price_list_id: Option<Uuid>,
        product_id: Option<Uuid>,
        uom_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<ProductPrice>, AppError> {
        let prices = self.prices.lock().expect("mutex test tidak poison");
        Ok(prices
            .iter()
            .filter(|item| {
                price_list_id.is_none_or(|id| item.price_list_id == id)
                    && product_id.is_none_or(|id| item.product_id == id)
                    && uom_id.is_none_or(|id| item.uom_id == id)
            })
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }

    async fn count(
        &self,
        price_list_id: Option<Uuid>,
        product_id: Option<Uuid>,
        uom_id: Option<Uuid>,
    ) -> Result<u64, AppError> {
        let prices = self.prices.lock().expect("mutex test tidak poison");
        Ok(prices
            .iter()
            .filter(|item| {
                price_list_id.is_none_or(|id| item.price_list_id == id)
                    && product_id.is_none_or(|id| item.product_id == id)
                    && uom_id.is_none_or(|id| item.uom_id == id)
            })
            .count() as u64)
    }

    async fn create(&self, price: &ProductPrice) -> Result<(), AppError> {
        self.prices
            .lock()
            .expect("mutex test tidak poison")
            .push(price.clone());
        Ok(())
    }

    async fn update(&self, price: &ProductPrice) -> Result<(), AppError> {
        let mut prices = self.prices.lock().expect("mutex test tidak poison");

        match prices.iter_mut().find(|item| item.id == price.id) {
            Some(existing) => {
                *existing = price.clone();
                Ok(())
            }
            None => Err(AppError::not_found("harga produk tidak ditemukan")),
        }
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let mut prices = self.prices.lock().expect("mutex test tidak poison");
        let before = prices.len();
        prices.retain(|item| item.id != id);
        if prices.len() == before {
            return Err(AppError::not_found("harga produk tidak ditemukan"));
        }
        Ok(())
    }
}

/// Repository in-memory untuk konversi satuan produk.
#[derive(Default)]
pub struct FakeProductUomConversionRepository {
    conversions: Mutex<Vec<ProductUomConversion>>,
}

impl FakeProductUomConversionRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.conversions
            .lock()
            .expect("mutex test tidak poison")
            .len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[async_trait::async_trait]
impl ProductUomConversionRepository for FakeProductUomConversionRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ProductUomConversion>, AppError> {
        let conversions = self.conversions.lock().expect("mutex test tidak poison");
        Ok(conversions.iter().find(|item| item.id == id).cloned())
    }

    async fn list(
        &self,
        product_id: Option<Uuid>,
        uom_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<ProductUomConversion>, AppError> {
        let conversions = self.conversions.lock().expect("mutex test tidak poison");
        Ok(conversions
            .iter()
            .filter(|item| {
                product_id.is_none_or(|id| item.product_id == id)
                    && uom_id.is_none_or(|id| item.uom_id == id)
            })
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }

    async fn count(&self, product_id: Option<Uuid>, uom_id: Option<Uuid>) -> Result<u64, AppError> {
        let conversions = self.conversions.lock().expect("mutex test tidak poison");
        Ok(conversions
            .iter()
            .filter(|item| {
                product_id.is_none_or(|id| item.product_id == id)
                    && uom_id.is_none_or(|id| item.uom_id == id)
            })
            .count() as u64)
    }

    async fn create(&self, conversion: &ProductUomConversion) -> Result<(), AppError> {
        self.conversions
            .lock()
            .expect("mutex test tidak poison")
            .push(conversion.clone());
        Ok(())
    }

    async fn update(&self, conversion: &ProductUomConversion) -> Result<(), AppError> {
        let mut conversions = self.conversions.lock().expect("mutex test tidak poison");

        match conversions.iter_mut().find(|item| item.id == conversion.id) {
            Some(existing) => {
                *existing = conversion.clone();
                Ok(())
            }
            None => Err(AppError::not_found(
                "konversi satuan produk tidak ditemukan",
            )),
        }
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let mut conversions = self.conversions.lock().expect("mutex test tidak poison");
        let before = conversions.len();
        conversions.retain(|item| item.id != id);
        if conversions.len() == before {
            return Err(AppError::not_found(
                "konversi satuan produk tidak ditemukan",
            ));
        }
        Ok(())
    }
}
