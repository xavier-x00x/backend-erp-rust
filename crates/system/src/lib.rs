//! Modul System: nomor urut dokumen dan proposal maker-checker.
//!
//! Modul ini tidak menyentuh tabel modul lain. Perubahan master data dijalankan
//! oleh [`ports::proposal_processor::ProposalProcessor`] yang didaftarkan modul
//! pemilik data (catalog, purchasing, finance) saat aplikasi start.
//!
//! Susunan lapisan mengikuti `MIGRATION_PLAN.md` Fase 4:
//! `domain` → `ports` → `cqrs` → `infrastructure`/`presentation`.

pub mod cqrs;
pub mod domain;
pub mod infrastructure;
pub mod ports;
pub mod presentation;

pub use presentation::router;
