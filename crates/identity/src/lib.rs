//! Modul Identity: user, sesi login, role, dan permission.
//!
//! Batas modul dijaga sesuai `rules.md`: modul lain tidak boleh menulis tabel
//! identity secara langsung. Susunan lapisan mengikuti `MIGRATION_PLAN.md`
//! Fase 4: `domain` → `ports` → `cqrs` → `infrastructure`/`presentation`.

pub mod cqrs;
pub mod domain;
pub mod infrastructure;
pub mod ports;
pub mod presentation;

pub use presentation::{public_router, router};
