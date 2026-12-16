//! Kode lintas modul: config, koneksi database, error, auth, dan utilitas bersama.
//!
//! Isi crate ini ditambah bertahap mengikuti `MIGRATION_PLAN.md`.
//! Jangan menaruh aturan bisnis milik satu modul di sini.

pub mod config;
pub mod database;
pub mod decimal_math;
pub mod error;
pub mod jwt;
pub mod middleware;
pub mod password;
pub mod permission;
pub mod rate_limit;
pub mod response;
pub mod session;
pub mod state;
pub mod time_conv;
pub mod token;
pub mod uow;
