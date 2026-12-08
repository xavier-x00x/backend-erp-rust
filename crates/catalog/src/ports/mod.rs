//! Trait yang dibutuhkan domain dari dunia luar (repository).

pub mod brand_repository;
pub mod category_repository;
pub mod price_list_item_repository;
pub mod price_list_repository;
pub mod product_composition_repository;
pub mod product_price_repository;
pub mod product_repository;
pub mod product_uom_conversion_repository;
pub mod tax_repository;
pub mod uom_repository;

#[cfg(test)]
pub mod testing;
