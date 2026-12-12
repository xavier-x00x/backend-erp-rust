//! Impor langsung tanpa maker-checker, khusus admin.
//!
//! Setiap payload dijalankan sendiri-sendiri; satu payload gagal tidak
//! membatalkan yang lain. Hasilnya berisi hitungan berhasil, gagal, dan pesan
//! gagal agar operator bisa memperbaiki baris yang salah.

use std::sync::Arc;

use axum::{Extension, Json, Router, extract::State, routing::post};
use shared::{error::AppError, response::ApiResponse, state::AppState};
use uuid::Uuid;
use validator::Validate;

use crate::{
    domain::proposal::{ACTION_CREATE, ACTION_DELETE, ACTION_UPDATE, ensure_action},
    ports::proposal_processor::{ProposalProcessor, ProposalRegistry},
    presentation::dto::{DirectImportRequest, DirectImportResponse},
};

/// Router impor langsung.
pub fn routes() -> Router<AppState> {
    Router::new().route("/api/v1/system/admin/import", post(import))
}

/// `POST /api/v1/system/admin/import` → hitungan hasil impor.
async fn import(
    State(_state): State<AppState>,
    Extension(registry): Extension<Arc<ProposalRegistry>>,
    user: shared::middleware::AuthUser,
    Json(req): Json<DirectImportRequest>,
) -> Result<Json<ApiResponse<DirectImportResponse>>, AppError> {
    if user.role != "admin" {
        return Err(AppError::forbidden("butuh role admin"));
    }
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let processor = registry.get(&req.entity_type)?;
    let action =
        ensure_action(&req.action_type).map_err(|err| AppError::validation(err.to_string()))?;
    let total = req.payloads.len();

    let mut success_count = 0u32;
    let mut errors = Vec::new();

    for payload in &req.payloads {
        if let Err(err) = jalankan(&*processor, &action, payload).await {
            errors.push(err.to_string());
        } else {
            success_count += 1;
        }
    }

    let error_count = u32::try_from(errors.len()).unwrap_or(u32::MAX);

    Ok(Json(ApiResponse::ok(DirectImportResponse {
        success_count,
        error_count,
        total,
        errors,
    })))
}

/// Menjalankan satu payload sesuai aksinya.
async fn jalankan(
    processor: &dyn ProposalProcessor,
    action: &str,
    payload: &serde_json::Value,
) -> Result<(), AppError> {
    let raw = payload.to_string();

    match action {
        ACTION_CREATE => {
            let payload_json = processor.format_payload(ACTION_CREATE, &raw).await?;
            processor.execute_create(&payload_json).await
        }
        ACTION_UPDATE => {
            let entity_id = entity_id_of(payload)?;
            let payload_json = processor.format_payload(ACTION_UPDATE, &raw).await?;
            processor.execute_update(entity_id, &payload_json).await
        }
        ACTION_DELETE => processor.execute_delete(entity_id_of(payload)?).await,
        lain => Err(AppError::validation(format!(
            "action_type {lain} tidak dikenal"
        ))),
    }
}

/// Menerima `"uuid"` atau `{"id": "uuid"}` sebagai penunjuk entity.
fn entity_id_of(payload: &serde_json::Value) -> Result<Uuid, AppError> {
    let raw = match payload {
        serde_json::Value::String(value) => Some(value.clone()),
        serde_json::Value::Object(map) => map
            .get("id")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string),
        _ => None,
    }
    .ok_or_else(|| AppError::validation("payload UPDATE/DELETE harus memuat id UUID"))?;

    Uuid::parse_str(&raw).map_err(|_| AppError::validation("id pada payload bukan UUID yang valid"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_diambil_dari_string_atau_objek() {
        let id = Uuid::now_v7();

        assert_eq!(
            entity_id_of(&serde_json::json!(id.to_string())).expect("string valid"),
            id
        );
        assert_eq!(
            entity_id_of(&serde_json::json!({ "id": id.to_string() })).expect("objek valid"),
            id
        );
    }

    #[test]
    fn payload_tanpa_id_ditolak() {
        let err = entity_id_of(&serde_json::json!({ "name": "Produk" }))
            .expect_err("tanpa id harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
    }
}
