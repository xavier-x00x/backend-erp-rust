//! Aturan bisnis modul sales. Tidak boleh menyentuh `sqlx` maupun `axum`.

pub mod customer;
pub mod point_exclusion;
pub mod pos_invoice;
pub mod pos_register;
pub mod pos_report;
pub mod pos_return;
pub mod pos_session;
pub mod promotion;
pub mod promotion_condition;
pub mod promotion_reward;
pub mod promotion_target_item;
pub mod promotion_usage_log;
pub mod sales_item_promotion;
pub mod sales_report;
