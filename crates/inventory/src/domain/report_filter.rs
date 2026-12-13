//! Kontrak filter laporan.
//!
//! Nama field sama dengan nama query string di route, supaya arti parameter
//! konsisten di semua laporan.

use bigdecimal::BigDecimal;
use jiff::Timestamp;
use uuid::Uuid;

#[derive(Debug, Clone, Default)]
pub struct StockValuationFilter {
    pub warehouse_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub stock_status: Option<String>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct StockMovementFilter {
    pub warehouse_id: Uuid,
    pub product_id: Uuid,
    pub start_date: Timestamp,
    pub end_date: Timestamp,
    pub movement_type: Option<String>,
    pub document_number: Option<String>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Debug, Clone, Default)]
pub struct LowStockFilter {
    pub warehouse_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub supply_source: Option<String>,
    pub threshold: Option<BigDecimal>,
}

#[derive(Debug, Clone)]
pub struct UnfulfilledTransferFilter {
    pub source_warehouse_id: Option<Uuid>,
    pub destination_warehouse_id: Option<Uuid>,
    pub store_id: Option<Uuid>,
    pub product_id: Option<Uuid>,
    pub status: Option<String>,
    pub start_date: Timestamp,
    pub end_date: Timestamp,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct DeadStockFilter {
    pub warehouse_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub product_id: Option<Uuid>,
    pub inactive_days: i64,
    pub classification: String,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Debug, Clone, Default)]
pub struct DocumentListFilter {
    pub status: Option<String>,
    pub product_name: Option<String>,
    pub start_date: Option<Timestamp>,
    pub end_date: Option<Timestamp>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

impl DocumentListFilter {
    pub fn limit(&self) -> u32 {
        self.limit.unwrap_or(50).clamp(1, 200)
    }

    pub fn offset(&self) -> u32 {
        self.offset.unwrap_or(0)
    }
}

#[derive(Debug, Clone, Default)]
pub struct StockTransferListFilter {
    pub warehouse_id: Option<Uuid>,
    pub status: Option<String>,
    pub start_date: Option<Timestamp>,
    pub end_date: Option<Timestamp>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

impl StockTransferListFilter {
    pub fn limit(&self) -> u32 {
        self.limit.unwrap_or(50).clamp(1, 200)
    }

    pub fn offset(&self) -> u32 {
        self.offset.unwrap_or(0)
    }
}

/// Potong daftar sesuai `limit` dan `offset`.
pub fn paginate<T>(items: Vec<T>, limit: Option<u32>, offset: Option<u32>) -> Vec<T> {
    let start = offset.unwrap_or(0) as usize;
    match limit {
        Some(limit) => items.into_iter().skip(start).take(limit as usize).collect(),
        None => items.into_iter().skip(start).collect(),
    }
}
