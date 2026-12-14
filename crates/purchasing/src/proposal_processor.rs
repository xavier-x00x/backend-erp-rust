//! Pemroses maker-checker untuk entitas purchasing.
//!
//! Modul system hanya mengenal trait `ProposalProcessor`; detail supplier dan
//! hubungan produk-supplier tetap di sini. Payload memakai bentuk body HTTP
//! (`CreateSupplierRequest`/`UpdateSupplierRequest`,
//! `CreateProductSupplierRequest`/`UpdateProductSupplierRequest`) supaya impor
//! massal bisa memakai JSON yang sama. `DELETE` berarti menonaktifkan baris
//! (`is_active = false`), bukan menghapusnya.

use std::sync::Arc;

use async_trait::async_trait;
use shared::error::AppError;
use sqlx::MySqlPool;
use system::{
    domain::proposal::{ACTION_CREATE, ACTION_UPDATE, ensure_action},
    ports::proposal_processor::{ProposalProcessor, ProposalRegistry},
};
use uuid::Uuid;

use crate::{
    cqrs::{
        commands::{
            create_product_supplier::{CreateProductSupplierCommand, CreateProductSupplierHandler},
            create_supplier::{CreateSupplierCommand, CreateSupplierHandler},
            create_supplier_category::{
                CreateSupplierCategoryCommand, CreateSupplierCategoryHandler,
            },
            deactivate_product_supplier::{
                DeactivateProductSupplierCommand, DeactivateProductSupplierHandler,
            },
            deactivate_supplier::{DeactivateSupplierCommand, DeactivateSupplierHandler},
            deactivate_supplier_category::{
                DeactivateSupplierCategoryCommand, DeactivateSupplierCategoryHandler,
            },
            update_product_supplier::{UpdateProductSupplierCommand, UpdateProductSupplierHandler},
            update_supplier::{UpdateSupplierCommand, UpdateSupplierHandler},
            update_supplier_category::{
                UpdateSupplierCategoryCommand, UpdateSupplierCategoryHandler,
            },
        },
        queries::{
            get_product_supplier::{GetProductSupplierHandler, GetProductSupplierQuery},
            get_supplier::{GetSupplierHandler, GetSupplierQuery},
            get_supplier_category::{GetSupplierCategoryHandler, GetSupplierCategoryQuery},
        },
    },
    domain::{
        product_supplier::{ProductSupplier, ProductSupplierError},
        supplier::{MAX_CODE_LEN, MAX_NAME_LEN, normalize},
        supplier_category::SupplierCategory,
    },
    infrastructure::repositories::{
        product_supplier_repository::SqlxProductSupplierRepository,
        supplier_category_repository::SqlxSupplierCategoryRepository,
        supplier_repository::SqlxSupplierRepository,
    },
    presentation::dto::{
        CreateProductSupplierRequest, CreateSupplierCategoryRequest, CreateSupplierRequest,
        ProductSupplierResponse, SupplierCategoryResponse, SupplierResponse,
        UpdateProductSupplierRequest, UpdateSupplierCategoryRequest, UpdateSupplierRequest,
    },
};

/// Pemroses proposal untuk `entity_type = SUPPLIER`.
pub struct SupplierProposalProcessor {
    pool: MySqlPool,
}

impl SupplierProposalProcessor {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    fn repo(&self) -> SqlxSupplierRepository {
        SqlxSupplierRepository::new(self.pool.clone())
    }
}

#[async_trait]
impl ProposalProcessor for SupplierProposalProcessor {
    async fn format_payload(
        &self,
        action_type: &str,
        raw_payload: &str,
    ) -> Result<String, AppError> {
        let action =
            ensure_action(action_type).map_err(|err| AppError::validation(err.to_string()))?;

        match action.as_str() {
            ACTION_CREATE => {
                let req: CreateSupplierRequest = parse(raw_payload)?;
                validate(Some(&req.code), Some(&req.name))?;

                Ok(serde_json::json!({
                    "code": req.code.trim(),
                    "name": req.name.trim(),
                    "contact_person": clean(req.contact_person),
                    "email": clean(req.email),
                    "phone": clean(req.phone),
                    "address": clean(req.address),
                })
                .to_string())
            }
            ACTION_UPDATE => {
                let req: UpdateSupplierRequest = parse(raw_payload)?;
                validate(req.code.as_deref(), req.name.as_deref())?;

                Ok(supplier_update_payload(&req).to_string())
            }
            _ => Err(AppError::validation(format!(
                "action {action} tidak memakai payload supplier"
            ))),
        }
    }

    async fn execute_create(&self, payload_json: &str) -> Result<(), AppError> {
        let req: CreateSupplierRequest = parse(payload_json)?;

        CreateSupplierHandler::new(&self.repo())
            .handle(CreateSupplierCommand {
                code: req.code,
                name: req.name,
                contact_person: req.contact_person,
                email: req.email,
                phone: req.phone,
                address: req.address,
            })
            .await
            .map(|_| ())
    }

    async fn execute_update(&self, entity_id: Uuid, payload_json: &str) -> Result<(), AppError> {
        let req: UpdateSupplierRequest = parse(payload_json)?;

        UpdateSupplierHandler::new(&self.repo())
            .handle(UpdateSupplierCommand {
                id: entity_id,
                code: req.code,
                name: req.name,
                contact_person: req.contact_person,
                email: req.email,
                phone: req.phone,
                address: req.address,
                is_active: req.is_active,
            })
            .await
            .map(|_| ())
    }

    async fn execute_delete(&self, entity_id: Uuid) -> Result<(), AppError> {
        DeactivateSupplierHandler::new(&self.repo())
            .handle(DeactivateSupplierCommand { id: entity_id })
            .await
    }

    async fn snapshot(&self, entity_id: Uuid) -> Result<Option<String>, AppError> {
        let repo = self.repo();
        let supplier = GetSupplierHandler::new(&repo)
            .handle(GetSupplierQuery { id: entity_id })
            .await?;

        serde_json::to_string(&SupplierResponse::from(&supplier))
            .map(Some)
            .map_err(|err| AppError::Internal(anyhow::Error::new(err)))
    }
}

/// Pemroses proposal untuk `entity_type = PRODUCT_SUPPLIER`.
pub struct ProductSupplierProposalProcessor {
    pool: MySqlPool,
}

impl ProductSupplierProposalProcessor {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    fn repo(&self) -> SqlxProductSupplierRepository {
        SqlxProductSupplierRepository::new(self.pool.clone())
    }
}

#[async_trait]
impl ProposalProcessor for ProductSupplierProposalProcessor {
    async fn format_payload(
        &self,
        action_type: &str,
        raw_payload: &str,
    ) -> Result<String, AppError> {
        let action =
            ensure_action(action_type).map_err(|err| AppError::validation(err.to_string()))?;

        match action.as_str() {
            ACTION_CREATE => {
                let req: CreateProductSupplierRequest = parse(raw_payload)?;
                validate_item(
                    req.product_id,
                    req.supplier_id,
                    req.lead_time_days,
                    req.min_order_quantity,
                    req.preferred_price.clone(),
                )?;
            }
            ACTION_UPDATE => {
                let req: UpdateProductSupplierRequest = parse(raw_payload)?;
                validate_item_update(
                    req.lead_time_days,
                    req.min_order_quantity,
                    req.preferred_price.clone(),
                )?;
            }
            _ => {
                return Err(AppError::validation(format!(
                    "action {action} tidak memakai payload produk-supplier"
                )));
            }
        }

        serde_json::from_str::<serde_json::Value>(raw_payload)
            .map(|value| value.to_string())
            .map_err(|err| AppError::validation(format!("payload bukan JSON: {err}")))
    }

    async fn execute_create(&self, payload_json: &str) -> Result<(), AppError> {
        let req: CreateProductSupplierRequest = parse(payload_json)?;

        CreateProductSupplierHandler::new(&self.repo())
            .handle(CreateProductSupplierCommand {
                product_id: req.product_id,
                supplier_id: req.supplier_id,
                lead_time_days: req.lead_time_days,
                min_order_quantity: req.min_order_quantity,
                preferred_price: req.preferred_price,
            })
            .await
            .map(|_| ())
    }

    async fn execute_update(&self, entity_id: Uuid, payload_json: &str) -> Result<(), AppError> {
        let req: UpdateProductSupplierRequest = parse(payload_json)?;

        UpdateProductSupplierHandler::new(&self.repo())
            .handle(UpdateProductSupplierCommand {
                id: entity_id,
                product_id: req.product_id,
                supplier_id: req.supplier_id,
                lead_time_days: req.lead_time_days,
                min_order_quantity: req.min_order_quantity,
                preferred_price: req.preferred_price,
                is_active: req.is_active,
            })
            .await
            .map(|_| ())
    }

    async fn execute_delete(&self, entity_id: Uuid) -> Result<(), AppError> {
        DeactivateProductSupplierHandler::new(&self.repo())
            .handle(DeactivateProductSupplierCommand { id: entity_id })
            .await
    }

    async fn snapshot(&self, entity_id: Uuid) -> Result<Option<String>, AppError> {
        let repo = self.repo();
        let item = GetProductSupplierHandler::new(&repo)
            .handle(GetProductSupplierQuery { id: entity_id })
            .await?;

        serde_json::to_string(&ProductSupplierResponse::from(&item))
            .map(Some)
            .map_err(|err| AppError::Internal(anyhow::Error::new(err)))
    }
}

/// Pemroses proposal untuk `entity_type = SUPPLIER_CATEGORY`.
pub struct SupplierCategoryProposalProcessor {
    pool: MySqlPool,
}

impl SupplierCategoryProposalProcessor {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    fn repo(&self) -> SqlxSupplierCategoryRepository {
        SqlxSupplierCategoryRepository::new(self.pool.clone())
    }
}

#[async_trait]
impl ProposalProcessor for SupplierCategoryProposalProcessor {
    async fn format_payload(
        &self,
        action_type: &str,
        raw_payload: &str,
    ) -> Result<String, AppError> {
        let action =
            ensure_action(action_type).map_err(|err| AppError::validation(err.to_string()))?;

        match action.as_str() {
            ACTION_CREATE => {
                let req: CreateSupplierCategoryRequest = parse(raw_payload)?;
                SupplierCategory::new(req.name.clone(), req.description.clone())
                    .map_err(|err| AppError::validation(err.to_string()))?;

                Ok(serde_json::json!({
                    "name": req.name.trim(),
                    "description": clean(req.description),
                })
                .to_string())
            }
            ACTION_UPDATE => {
                let req: UpdateSupplierCategoryRequest = parse(raw_payload)?;
                if let Some(name) = &req.name {
                    crate::domain::supplier_category::normalize(name.clone(), 100)
                        .map_err(|err| AppError::validation(err.to_string()))?;
                }

                Ok(supplier_category_update_payload(&req).to_string())
            }
            _ => Err(AppError::validation(format!(
                "action {action} tidak memakai payload kategori supplier"
            ))),
        }
    }

    async fn execute_create(&self, payload_json: &str) -> Result<(), AppError> {
        let req: CreateSupplierCategoryRequest = parse(payload_json)?;

        CreateSupplierCategoryHandler::new(&self.repo())
            .handle(CreateSupplierCategoryCommand {
                name: req.name,
                description: req.description,
            })
            .await
            .map(|_| ())
    }

    async fn execute_update(&self, entity_id: Uuid, payload_json: &str) -> Result<(), AppError> {
        let req: UpdateSupplierCategoryRequest = parse(payload_json)?;

        UpdateSupplierCategoryHandler::new(&self.repo())
            .handle(UpdateSupplierCategoryCommand {
                id: entity_id,
                name: req.name,
                description: req.description,
                is_active: req.is_active,
            })
            .await
            .map(|_| ())
    }

    async fn execute_delete(&self, entity_id: Uuid) -> Result<(), AppError> {
        DeactivateSupplierCategoryHandler::new(&self.repo())
            .handle(DeactivateSupplierCategoryCommand { id: entity_id })
            .await
    }

    async fn snapshot(&self, entity_id: Uuid) -> Result<Option<String>, AppError> {
        let repo = self.repo();
        let category = GetSupplierCategoryHandler::new(&repo)
            .handle(GetSupplierCategoryQuery { id: entity_id })
            .await?;

        serde_json::to_string(&SupplierCategoryResponse::from(&category))
            .map(Some)
            .map_err(|err| AppError::Internal(anyhow::Error::new(err)))
    }
}

fn supplier_category_update_payload(req: &UpdateSupplierCategoryRequest) -> serde_json::Value {
    let mut map = serde_json::Map::new();

    if let Some(name) = &req.name {
        map.insert("name".to_string(), serde_json::json!(name.trim()));
    }
    if let Some(value) = req.description.clone().map(clean) {
        map.insert("description".to_string(), serde_json::json!(value));
    }
    if let Some(is_active) = req.is_active {
        map.insert("is_active".to_string(), serde_json::json!(is_active));
    }

    serde_json::Value::Object(map)
}

/// Mendaftarkan pemroses purchasing ke registry milik modul system.
pub fn register_proposal_processors(registry: &mut ProposalRegistry, pool: MySqlPool) {
    registry.register(
        "SUPPLIER",
        Arc::new(SupplierProposalProcessor::new(pool.clone())),
    );
    registry.register(
        "PRODUCT_SUPPLIER",
        Arc::new(ProductSupplierProposalProcessor::new(pool.clone())),
    );
    registry.register(
        "SUPPLIER_CATEGORY",
        Arc::new(SupplierCategoryProposalProcessor::new(pool)),
    );
}

fn parse<T: serde::de::DeserializeOwned>(raw: &str) -> Result<T, AppError> {
    serde_json::from_str(raw)
        .map_err(|err| AppError::validation(format!("payload supplier tidak valid: {err}")))
}

/// Cek aturan domain sebelum proposal disimpan.
fn validate_item(
    product_id: Uuid,
    supplier_id: Uuid,
    lead_time_days: Option<i32>,
    min_order_quantity: Option<bigdecimal::BigDecimal>,
    preferred_price: Option<bigdecimal::BigDecimal>,
) -> Result<(), AppError> {
    ProductSupplier::new(
        product_id,
        supplier_id,
        lead_time_days,
        min_order_quantity,
        preferred_price,
    )
    .map(|_| ())
    .map_err(|err| AppError::validation(err.to_string()))
}

/// Aturan domain untuk `code` dan `name`, dipakai saat pengajuan.
///
/// Handler `CREATE`/`UPDATE` sudah memvalidasi seluruh field saat persetujuan,
/// jadi cek di sini hanya agar payload rusak ditolak lebih awal. Field yang
/// tidak dikirim memakai nilai lama, jadi tidak ikut divalidasi.
fn validate(code: Option<&str>, name: Option<&str>) -> Result<(), AppError> {
    check_field(code, MAX_CODE_LEN)?;
    check_field(name, MAX_NAME_LEN)
}

fn check_field(value: Option<&str>, max: usize) -> Result<(), AppError> {
    match value {
        Some(text) => normalize(text.to_string(), max)
            .map(|_| ())
            .map_err(|err| AppError::validation(err.to_string())),
        None => Ok(()),
    }
}

/// Cek field produk-supplier yang dikirim saat pengajuan ubah.
fn validate_item_update(
    lead_time_days: Option<i32>,
    min_order_quantity: Option<bigdecimal::BigDecimal>,
    preferred_price: Option<Option<bigdecimal::BigDecimal>>,
) -> Result<(), AppError> {
    if lead_time_days.is_some_and(|value| value < 0) {
        return Err(AppError::validation(
            ProductSupplierError::LeadTimeNegatif.to_string(),
        ));
    }
    if min_order_quantity.is_some_and(|value| value < 1) {
        return Err(AppError::validation(
            ProductSupplierError::MinOrderTidakValid.to_string(),
        ));
    }
    let zero = bigdecimal::BigDecimal::from(0);
    if preferred_price.flatten().is_some_and(|value| value < zero) {
        return Err(AppError::validation(
            ProductSupplierError::HargaNegatif.to_string(),
        ));
    }

    Ok(())
}

/// Payload ubah supplier tanpa field yang tidak dikirim.
///
/// Field yang tidak dikirim harus tetap tidak ada, supaya handler memakai
/// nilai lama dan bukan mengosongkannya.
fn supplier_update_payload(req: &UpdateSupplierRequest) -> serde_json::Value {
    let mut map = serde_json::Map::new();

    if let Some(code) = &req.code {
        map.insert("code".to_string(), serde_json::json!(code.trim()));
    }
    if let Some(name) = &req.name {
        map.insert("name".to_string(), serde_json::json!(name.trim()));
    }
    for (key, value) in [
        ("contact_person", req.contact_person.clone()),
        ("email", req.email.clone()),
        ("phone", req.phone.clone()),
        ("address", req.address.clone()),
    ] {
        if let Some(value) = value.map(clean) {
            map.insert(key.to_string(), serde_json::json!(value));
        }
    }
    if let Some(is_active) = req.is_active {
        map.insert("is_active".to_string(), serde_json::json!(is_active));
    }

    serde_json::Value::Object(map)
}

fn clean(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}
