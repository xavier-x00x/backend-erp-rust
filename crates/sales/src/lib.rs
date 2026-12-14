//! Modul Sales: sesi POS, invoice penjualan, retur, customer.
//!
//! Batas modul dijaga sesuai `rules.md`: modul lain tidak boleh mengakses
//! tabel sales secara langsung.
//!
//! Susunan lapisan mengikuti `MIGRATION_PLAN.md` Fase 9:
//! `domain` → `ports` → `cqrs` → `infrastructure`/`presentation`.

pub mod cqrs;
pub mod domain;
pub mod infrastructure;
pub mod ports;
pub mod presentation;
pub mod stock_units;

pub use presentation::router;
