//! Router modul system.
//!
//! Semua route butuh token (dipasang `apps/api`). Registry pemroses disuntikkan
//! lewat `Extension` karena `AppState` tidak boleh bergantung pada modul system.

pub mod import;
pub mod proposals;

use std::sync::Arc;

use axum::{Extension, Router};
use shared::state::AppState;

use crate::ports::proposal_processor::ProposalRegistry;

/// Router system: proposal maker-checker dan impor langsung.
pub fn router(registry: Arc<ProposalRegistry>) -> Router<AppState> {
    Router::new()
        .merge(proposals::routes())
        .merge(import::routes())
        .layer(Extension(registry))
}
