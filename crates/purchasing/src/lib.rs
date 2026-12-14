//! Modul Purchasing: supplier, purchase order, penerimaan, invoice AP.
//!
//! Batas modul dijaga sesuai `rules.md`: modul lain tidak boleh mengakses
//! tabel purchasing secara langsung.
pub mod cqrs;
pub mod domain;
pub mod infrastructure;
pub mod ports;
pub mod presentation;
pub mod proposal_processor;
pub mod stock_units;

pub use presentation::router;
