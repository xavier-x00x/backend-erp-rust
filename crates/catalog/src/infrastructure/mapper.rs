//! Konversi model database ke entity domain.

use shared::{error::AppError, time_conv::sql_to_ts};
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
    infrastructure::models::{
        BrandRow, CategoryRow, PriceListItemRow, PriceListRow, ProductCompositionRow,
        ProductPriceRow, ProductRow, ProductUomConversionRow, TaxRow, UomRow,
    },
};

impl TryFrom<BrandRow> for Brand {
    type Error = AppError;

    fn try_from(row: BrandRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id brand tidak valid")))?,
            name: row.name,
            description: row.description,
            is_active: row.is_active,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

impl TryFrom<CategoryRow> for Category {
    type Error = AppError;

    fn try_from(row: CategoryRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id kategori tidak valid")))?,
            name: row.name,
            description: row.description,
            parent_id: row
                .parent_id
                .map(|value| {
                    Uuid::parse_str(&value).map_err(|_| {
                        AppError::Internal(anyhow::anyhow!("parent_id kategori tidak valid"))
                    })
                })
                .transpose()?,
            is_active: row.is_active,
            sort_order: row.sort_order,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

impl TryFrom<UomRow> for Uom {
    type Error = AppError;

    fn try_from(row: UomRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id satuan tidak valid")))?,
            code: row.code,
            name: row.name,
            abbreviation: row.abbreviation,
            is_active: row.is_active,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

impl TryFrom<TaxRow> for Tax {
    type Error = AppError;

    fn try_from(row: TaxRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id pajak tidak valid")))?,
            code: row.code,
            name: row.name,
            rate: row.rate,
            is_active: row.is_active,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

impl TryFrom<ProductRow> for Product {
    type Error = AppError;

    fn try_from(row: ProductRow) -> Result<Self, Self::Error> {
        let category_id = row
            .category_id
            .as_deref()
            .map(Uuid::parse_str)
            .transpose()
            .map_err(|_| AppError::Internal(anyhow::anyhow!("id kategori tidak valid")))?;
        let brand_id = row
            .brand_id
            .as_deref()
            .map(Uuid::parse_str)
            .transpose()
            .map_err(|_| AppError::Internal(anyhow::anyhow!("id brand tidak valid")))?;

        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id produk tidak valid")))?,
            sku: row.sku,
            name: row.name,
            description: row.description,
            category_id,
            brand_id,
            price: row.price,
            cost_price: row.cost_price,
            stock_quantity: row.stock_quantity,
            is_active: row.is_active,
            is_tracked: row.is_tracked,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

impl TryFrom<PriceListRow> for PriceList {
    type Error = AppError;

    fn try_from(row: PriceListRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id daftar harga tidak valid")))?,
            name: row.name,
            description: row.description,
            is_active: row.is_active,
            starts_at: row.starts_at.map(sql_to_ts).transpose()?,
            ends_at: row.ends_at.map(sql_to_ts).transpose()?,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

impl TryFrom<PriceListItemRow> for PriceListItem {
    type Error = AppError;

    fn try_from(row: PriceListItemRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id item harga tidak valid")))?,
            price_list_id: Uuid::parse_str(&row.price_list_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id daftar harga tidak valid")))?,
            product_id: Uuid::parse_str(&row.product_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id produk tidak valid")))?,
            price: row.price,
            valid_from: row.valid_from.map(sql_to_ts).transpose()?,
            valid_until: row.valid_until.map(sql_to_ts).transpose()?,
            created_at: sql_to_ts(row.created_at)?,
        })
    }
}

impl TryFrom<ProductCompositionRow> for ProductComposition {
    type Error = AppError;

    fn try_from(row: ProductCompositionRow) -> Result<Self, Self::Error> {
        let uom_id = Uuid::parse_str(&row.uom_id)
            .map_err(|_| AppError::Internal(anyhow::anyhow!("id satuan tidak valid")))?;

        let work_center_id = row
            .work_center_id
            .as_deref()
            .map(Uuid::parse_str)
            .transpose()
            .map_err(|_| AppError::Internal(anyhow::anyhow!("id work center tidak valid")))?;

        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id komposisi tidak valid")))?,
            parent_product_id: Uuid::parse_str(&row.parent_product_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id produk tidak valid")))?,
            component_product_id: Uuid::parse_str(&row.component_product_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id komponen tidak valid")))?,
            quantity: row.quantity,
            scrap_percentage: row.scrap_percentage,
            uom_id,
            work_center_id,
            deleted_at: row.deleted_at.map(sql_to_ts).transpose()?,
            created_at: sql_to_ts(row.created_at)?,
        })
    }
}

impl TryFrom<ProductPriceRow> for ProductPrice {
    type Error = AppError;

    fn try_from(row: ProductPriceRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id harga produk tidak valid")))?,
            price_list_id: Uuid::parse_str(&row.price_list_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id daftar harga tidak valid")))?,
            product_id: Uuid::parse_str(&row.product_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id produk tidak valid")))?,
            uom_id: Uuid::parse_str(&row.uom_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id satuan tidak valid")))?,
            markup_pct: row.markup_pct,
            sell_price: row.sell_price,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

impl TryFrom<ProductUomConversionRow> for ProductUomConversion {
    type Error = AppError;

    fn try_from(row: ProductUomConversionRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id konversi tidak valid")))?,
            product_id: Uuid::parse_str(&row.product_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id produk tidak valid")))?,
            uom_id: Uuid::parse_str(&row.uom_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id satuan tidak valid")))?,
            conversion_rate: row.conversion_rate,
            barcode: row.barcode,
            length: row.length,
            width: row.width,
            height: row.height,
            weight: row.weight,
            is_stackable: row.is_stackable,
            max_stack_layer: row.max_stack_layer,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}
