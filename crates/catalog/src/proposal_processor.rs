//! Pemroses maker-checker untuk entitas catalog.
//!
//! Modul system hanya mengenal trait `ProposalProcessor`; detail entitas tetap di
//! sini. Payload memakai bentuk body HTTP (`CreateProductRequest`,
//! `UpdateProductRequest`, `CreateProductPriceRequest`,
//! `UpdateProductPriceRequest`) supaya impor massal bisa memakai JSON yang sama
//! dengan endpoint biasa.
//!
//! Yang punya pemroses: `PRODUCT` dan `PRODUCT_PRICE`. `TAX`, `CATEGORY`,
//! `BRAND`, dan `UOM` tidak lewat maker-checker.

use std::sync::Arc;

use async_trait::async_trait;
use bigdecimal::BigDecimal;
use shared::error::AppError;
use sqlx::MySqlPool;
use system::{
    domain::proposal::{ACTION_CREATE, ACTION_UPDATE, ensure_action},
    ports::proposal_processor::{ProposalProcessor, ProposalRegistry},
};
use uuid::Uuid;
use validator::Validate;

use crate::{
    cqrs::{
        commands::{
            create_product::{CreateProductCommand, CreateProductHandler},
            create_product_price::{CreateProductPriceCommand, CreateProductPriceHandler},
            deactivate_product::{DeactivateProductCommand, DeactivateProductHandler},
            delete_product_price::{DeleteProductPriceCommand, DeleteProductPriceHandler},
            update_product::{UpdateProductCommand, UpdateProductHandler},
            update_product_price::{UpdateProductPriceCommand, UpdateProductPriceHandler},
        },
        queries::{
            get_product::{GetProductHandler, GetProductQuery},
            get_product_price::{GetProductPriceHandler, GetProductPriceQuery},
        },
    },
    infrastructure::repositories::{
        product_price_repository::SqlxProductPriceRepository,
        product_repository::SqlxProductRepository,
    },
    presentation::dto::{
        CreateProductPriceRequest, CreateProductRequest, ProductPriceResponse, ProductResponse,
        UpdateProductPriceRequest, UpdateProductRequest,
    },
};

/// Pemroses proposal untuk `entity_type = PRODUCT`.
pub struct CatalogProposalProcessor {
    pool: MySqlPool,
}

impl CatalogProposalProcessor {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    fn repo(&self) -> SqlxProductRepository {
        SqlxProductRepository::new(self.pool.clone())
    }

    /// Memeriksa payload dengan DTO yang sama seperti endpoint HTTP.
    fn validate_payload(action: &str, raw: &str) -> Result<serde_json::Value, AppError> {
        let action = ensure_action(action).map_err(|err| AppError::validation(err.to_string()))?;

        match action.as_str() {
            ACTION_CREATE => {
                let req: CreateProductRequest = parse(raw, "produk")?;
                req.validate()
                    .map_err(|err| AppError::validation(err.to_string()))?;
            }
            ACTION_UPDATE => {
                let req: UpdateProductRequest = parse(raw, "produk")?;
                req.validate()
                    .map_err(|err| AppError::validation(err.to_string()))?;
            }
            _ => {
                return Err(AppError::validation(format!(
                    "action {action} tidak memakai payload produk"
                )));
            }
        }

        parse_json(raw, "produk")
    }
}

#[async_trait]
impl ProposalProcessor for CatalogProposalProcessor {
    async fn format_payload(
        &self,
        action_type: &str,
        raw_payload: &str,
    ) -> Result<String, AppError> {
        Ok(Self::validate_payload(action_type, raw_payload)?.to_string())
    }

    async fn execute_create(&self, payload_json: &str) -> Result<(), AppError> {
        let req: CreateProductRequest = parse(payload_json, "produk")?;
        req.validate()
            .map_err(|err| AppError::validation(err.to_string()))?;

        let mut cmd = CreateProductCommand {
            sku: req.sku,
            name: req.name,
            description: req.description,
            category_id: req.category_id,
            brand_id: req.brand_id,
            price: parse_decimal(&req.price, "harga")?,
            cost_price: None,
            stock_quantity: req.stock_quantity.unwrap_or(0),
            is_tracked: req.is_tracked,
        };
        cmd.cost_price = req
            .cost_price
            .as_deref()
            .map(|value| parse_decimal(value, "harga pokok"))
            .transpose()?;

        CreateProductHandler::new(&self.repo())
            .handle(cmd)
            .await
            .map(|_| ())
    }

    async fn execute_update(&self, entity_id: Uuid, payload_json: &str) -> Result<(), AppError> {
        let req: UpdateProductRequest = parse(payload_json, "produk")?;
        req.validate()
            .map_err(|err| AppError::validation(err.to_string()))?;

        let mut cmd = UpdateProductCommand {
            id: entity_id,
            sku: req.sku,
            name: req.name,
            description: req.description,
            category_id: req.category_id,
            brand_id: req.brand_id,
            price: parse_decimal(&req.price, "harga")?,
            cost_price: None,
            stock_quantity: req.stock_quantity,
            is_tracked: req.is_tracked,
            is_active: req.is_active,
        };
        cmd.cost_price = req
            .cost_price
            .as_deref()
            .map(|value| parse_decimal(value, "harga pokok"))
            .transpose()?;

        UpdateProductHandler::new(&self.repo())
            .handle(cmd)
            .await
            .map(|_| ())
    }

    async fn execute_delete(&self, entity_id: Uuid) -> Result<(), AppError> {
        DeactivateProductHandler::new(&self.repo())
            .handle(DeactivateProductCommand { id: entity_id })
            .await
    }

    async fn snapshot(&self, entity_id: Uuid) -> Result<Option<String>, AppError> {
        let repo = self.repo();
        let product = GetProductHandler::new(&repo)
            .handle(GetProductQuery { id: entity_id })
            .await?;

        to_json(&ProductResponse::from(&product))
    }
}

/// Pemroses proposal untuk `entity_type = PRODUCT_PRICE`.
pub struct ProductPriceProposalProcessor {
    pool: MySqlPool,
}

impl ProductPriceProposalProcessor {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    fn repo(&self) -> SqlxProductPriceRepository {
        SqlxProductPriceRepository::new(self.pool.clone())
    }

    /// Memeriksa payload dengan DTO yang sama seperti endpoint HTTP.
    fn validate_payload(action: &str, raw: &str) -> Result<serde_json::Value, AppError> {
        let action = ensure_action(action).map_err(|err| AppError::validation(err.to_string()))?;

        match action.as_str() {
            ACTION_CREATE => {
                let req: CreateProductPriceRequest = parse(raw, "harga produk")?;
                req.validate()
                    .map_err(|err| AppError::validation(err.to_string()))?;
            }
            ACTION_UPDATE => {
                let req: UpdateProductPriceRequest = parse(raw, "harga produk")?;
                req.validate()
                    .map_err(|err| AppError::validation(err.to_string()))?;
            }
            _ => {
                return Err(AppError::validation(format!(
                    "action {action} tidak memakai payload harga produk"
                )));
            }
        }

        parse_json(raw, "harga produk")
    }
}

#[async_trait]
impl ProposalProcessor for ProductPriceProposalProcessor {
    async fn format_payload(
        &self,
        action_type: &str,
        raw_payload: &str,
    ) -> Result<String, AppError> {
        Ok(Self::validate_payload(action_type, raw_payload)?.to_string())
    }

    async fn execute_create(&self, payload_json: &str) -> Result<(), AppError> {
        let req: CreateProductPriceRequest = parse(payload_json, "harga produk")?;
        req.validate()
            .map_err(|err| AppError::validation(err.to_string()))?;

        CreateProductPriceHandler::new(&self.repo())
            .handle(CreateProductPriceCommand {
                price_list_id: req.price_list_id,
                product_id: req.product_id,
                uom_id: req.uom_id,
                markup_pct: parse_markup(&req.markup_pct)?,
                sell_price: parse_decimal(&req.sell_price, "harga jual")?,
            })
            .await
            .map(|_| ())
    }

    async fn execute_update(&self, entity_id: Uuid, payload_json: &str) -> Result<(), AppError> {
        let req: UpdateProductPriceRequest = parse(payload_json, "harga produk")?;
        req.validate()
            .map_err(|err| AppError::validation(err.to_string()))?;

        UpdateProductPriceHandler::new(&self.repo())
            .handle(UpdateProductPriceCommand {
                id: entity_id,
                price_list_id: req.price_list_id,
                product_id: req.product_id,
                uom_id: req.uom_id,
                markup_pct: parse_markup(&req.markup_pct)?,
                sell_price: parse_decimal(&req.sell_price, "harga jual")?,
            })
            .await
            .map(|_| ())
    }

    async fn execute_delete(&self, entity_id: Uuid) -> Result<(), AppError> {
        DeleteProductPriceHandler::new(&self.repo())
            .handle(DeleteProductPriceCommand { id: entity_id })
            .await
    }

    async fn snapshot(&self, entity_id: Uuid) -> Result<Option<String>, AppError> {
        let repo = self.repo();
        let price = GetProductPriceHandler::new(&repo)
            .handle(GetProductPriceQuery { id: entity_id })
            .await?;

        to_json(&ProductPriceResponse::from(&price))
    }
}

/// Mendaftarkan pemroses catalog ke registry milik modul system.
pub fn register_proposal_processors(registry: &mut ProposalRegistry, pool: MySqlPool) {
    registry.register(
        "PRODUCT",
        Arc::new(CatalogProposalProcessor::new(pool.clone())),
    );
    registry.register(
        "PRODUCT_PRICE",
        Arc::new(ProductPriceProposalProcessor::new(pool)),
    );
}

fn parse<T: serde::de::DeserializeOwned>(raw: &str, label: &str) -> Result<T, AppError> {
    serde_json::from_str(raw)
        .map_err(|err| AppError::validation(format!("payload {label} tidak valid: {err}")))
}

fn parse_json(raw: &str, label: &str) -> Result<serde_json::Value, AppError> {
    serde_json::from_str(raw)
        .map_err(|err| AppError::validation(format!("payload {label} bukan JSON: {err}")))
}

fn to_json<T: serde::Serialize>(value: &T) -> Result<Option<String>, AppError> {
    serde_json::to_string(value)
        .map(Some)
        .map_err(|err| AppError::Internal(anyhow::Error::new(err)))
}

fn parse_decimal(raw: &str, field: &str) -> Result<BigDecimal, AppError> {
    raw.trim()
        .parse()
        .map_err(|_| AppError::validation(format!("{field} bukan desimal yang valid")))
}

/// Markup kosong berarti `0`, sama dengan perilaku endpoint HTTP.
fn parse_markup(raw: &str) -> Result<BigDecimal, AppError> {
    if raw.trim().is_empty() {
        return Ok(BigDecimal::from(0));
    }

    parse_decimal(raw, "persentase markup")
}
