//! Aturan bisnis modul sales. Tidak boleh menyentuh `sqlx` maupun `axum`.

pub mod customer;
pub mod pos_invoice;
pub mod pos_register;
pub mod pos_return;
pub mod pos_session;
pub mod promotion;
