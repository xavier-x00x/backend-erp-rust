//! Aplikasi HTTP: penyusunan router dan handler dasar.
//!
//! `main.rs` hanya mengurus startup; seluruh bentuk route ada di `app.rs` agar
//! bisa diuji tanpa menjalankan server.

pub mod app;

pub use app::{AppState, router};
