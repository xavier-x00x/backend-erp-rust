//! Modul Catalog: brand, kategori, produk, satuan, dan harga dasar.
//!
//! Batas modul dijaga sesuai `rules.md`: modul lain tidak boleh mengakses
//! tabel catalog secara langsung.
//!
//! Susunan lapisan mengikuti `MIGRATION_PLAN.md` Fase 4:
//! `domain` → `ports` → `cqrs` → `infrastructure`/`presentation`.

pub mod cqrs;
pub mod domain;
pub mod infrastructure;
pub mod ports;
pub mod presentation;
pub mod proposal_processor;

pub use presentation::router;
