//! Handler proposal maker-checker: ajukan, daftar, detail, setujui.

use std::sync::Arc;

use axum::{
    Extension, Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
};
use shared::{
    error::AppError,
    middleware::AuthUser,
    response::{ApiResponse, Meta},
    state::AppState,
};
use uuid::Uuid;
use validator::Validate;

use crate::{
    cqrs::{
        commands::{
            approve::{ApproveProposalCommand, ApproveProposalHandler},
            submit::{SubmitItem, SubmitProposalCommand, SubmitProposalHandler},
        },
        queries::{
            get_proposal::{GetProposalHandler, GetProposalQuery},
            list_proposals::{DEFAULT_LIMIT, ListProposalsHandler, ListProposalsQuery},
        },
    },
    infrastructure::repositories::{
        number_sequence_repository::SqlxNumberSequenceRepository,
        proposal_repository::SqlxProposalRepository,
    },
    ports::proposal_processor::ProposalRegistry,
    presentation::dto::{ListProposalsParams, ProposalResponse, SubmitProposalRequest},
};

/// Router proposal. Registry disuntikkan sebagai extension oleh `router()`.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/system/proposals",
            get(list_proposals).post(submit_proposal),
        )
        .route("/api/v1/system/proposals/{id}", get(get_proposal))
        .route(
            "/api/v1/system/proposals/{id}/approve",
            post(approve_proposal),
        )
}

/// `POST /api/v1/system/proposals` → `201` proposal `PENDING`.
async fn submit_proposal(
    State(state): State<AppState>,
    Extension(registry): Extension<Arc<ProposalRegistry>>,
    user: AuthUser,
    Json(req): Json<SubmitProposalRequest>,
) -> Result<(StatusCode, Json<ApiResponse<ProposalResponse>>), AppError> {
    req.validate()
        .map_err(|err| AppError::validation(err.to_string()))?;

    let proposals = SqlxProposalRepository::new(state.pool.clone());
    let sequences = SqlxNumberSequenceRepository::new();

    let items = req
        .items
        .into_iter()
        .map(|item| SubmitItem {
            entity_id: item.entity_id,
            action_type: item.action_type,
            payload_json: item.payload_json,
        })
        .collect();

    let mut uow = shared::uow::UnitOfWork::begin(&state.pool).await?;
    let proposal = SubmitProposalHandler::new(&proposals, &sequences, &registry)
        .handle(
            &mut uow,
            SubmitProposalCommand {
                entity_type: req.entity_type,
                action_type: req.action_type,
                proposed_by_id: user.user_id,
                reason: req.reason,
                items,
            },
        )
        .await?;
    uow.commit().await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(ProposalResponse::from(&proposal))),
    ))
}

/// `GET /api/v1/system/proposals?status=PENDING` → daftar berhalaman.
async fn list_proposals(
    State(state): State<AppState>,
    Query(params): Query<ListProposalsParams>,
) -> Result<Json<ApiResponse<Vec<ProposalResponse>>>, AppError> {
    let proposals = SqlxProposalRepository::new(state.pool.clone());

    let hasil = ListProposalsHandler::new(&proposals)
        .handle(ListProposalsQuery {
            page: params.page.unwrap_or(1),
            limit: params.limit.unwrap_or(DEFAULT_LIMIT),
            entity_type: params.entity_type,
            status: params.status,
            reference_number: params.reference_number,
        })
        .await?;

    let data: Vec<ProposalResponse> = hasil.items.iter().map(ProposalResponse::from).collect();

    Ok(Json(ApiResponse::with_meta(
        data,
        Meta::new(hasil.page, hasil.limit, hasil.total),
    )))
}

/// `GET /api/v1/system/proposals/{id}` → detail beserta item.
async fn get_proposal(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<ProposalResponse>>, AppError> {
    let id = parse_id(&id)?;
    let proposals = SqlxProposalRepository::new(state.pool.clone());

    let proposal = GetProposalHandler::new(&proposals)
        .handle(GetProposalQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(ProposalResponse::from(&proposal))))
}

/// `POST /api/v1/system/proposals/{id}/approve` → proposal `APPROVED`.
async fn approve_proposal(
    State(state): State<AppState>,
    Extension(registry): Extension<Arc<ProposalRegistry>>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<ProposalResponse>>, AppError> {
    let id = parse_id(&id)?;
    let proposals = SqlxProposalRepository::new(state.pool.clone());

    let proposal = ApproveProposalHandler::new(&proposals, &registry)
        .handle(ApproveProposalCommand {
            proposal_id: id,
            reviewed_by_id: user.user_id,
        })
        .await?;

    Ok(Json(ApiResponse::ok(ProposalResponse::from(&proposal))))
}

fn parse_id(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|_| AppError::validation("id proposal bukan UUID yang valid"))
}
