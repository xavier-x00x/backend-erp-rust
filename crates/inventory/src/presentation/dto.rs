use crate::domain::store::Store;
use crate::domain::warehouse::Warehouse;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct CreateStoreRequest {
    pub code: String,
    pub name: String,
    pub address: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateStoreRequest {
    pub code: String,
    pub name: String,
    pub address: Option<String>,
    pub is_active: bool,
}

#[derive(serde::Serialize)]
pub struct StoreResponse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub address: Option<String>,
    pub is_active: bool,
}
impl From<&Store> for StoreResponse {
    fn from(s: &Store) -> Self {
        Self {
            id: s.id,
            code: s.code.clone(),
            name: s.name.clone(),
            address: s.address.clone(),
            is_active: s.is_active,
        }
    }
}

#[derive(Deserialize)]
pub struct CreateWarehouseRequest {
    pub store_id: Uuid,
    pub code: String,
    pub name: String,
}

#[derive(Deserialize)]
pub struct UpdateWarehouseRequest {
    pub store_id: Uuid,
    pub code: String,
    pub name: String,
    pub is_active: bool,
}

#[derive(serde::Serialize)]
pub struct WarehouseResponse {
    pub id: Uuid,
    pub store_id: Option<Uuid>,
    pub code: String,
    pub name: String,
    pub is_active: bool,
}
impl From<&Warehouse> for WarehouseResponse {
    fn from(w: &Warehouse) -> Self {
        Self {
            id: w.id,
            store_id: w.store_id,
            code: w.code.clone(),
            name: w.name.clone(),
            is_active: w.is_active,
        }
    }
}

#[derive(serde::Deserialize)]
pub struct CreateWorkCenterRequest {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(serde::Deserialize)]
pub struct UpdateWorkCenterRequest {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
}

#[derive(serde::Serialize)]
pub struct WorkCenterResponse {
    pub id: uuid::Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
}
impl From<&crate::domain::work_center::WorkCenter> for WorkCenterResponse {
    fn from(w: &crate::domain::work_center::WorkCenter) -> Self {
        Self {
            id: w.id,
            code: w.code.clone(),
            name: w.name.clone(),
            description: w.description.clone(),
            is_active: w.is_active,
        }
    }
}
