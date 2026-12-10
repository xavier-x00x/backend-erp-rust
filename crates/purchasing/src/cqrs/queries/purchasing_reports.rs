use crate::{
    domain::purchasing_report::{ProductPurchaseAnalysis, PurchasingSummary, UnfulfilledOrders},
    ports::purchasing_report_repository::PurchasingReportRepository,
};
use jiff::civil::Date;
use shared::error::AppError;
use uuid::Uuid;

/// Parameter bersama laporan pembelian.
pub struct ReportRange {
    pub start_date: Date,
    pub end_date: Date,
    pub supplier_id: Option<Uuid>,
}

pub struct PurchasingSummaryHandler<'a> {
    repo: &'a dyn PurchasingReportRepository,
}

impl<'a> PurchasingSummaryHandler<'a> {
    pub fn new(repo: &'a dyn PurchasingReportRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, range: ReportRange) -> Result<PurchasingSummary, AppError> {
        if range.start_date > range.end_date {
            return Err(AppError::validation(
                "tanggal mulai tidak boleh setelah tanggal akhir",
            ));
        }
        self.repo
            .summary(range.start_date, range.end_date, range.supplier_id)
            .await
    }
}

pub struct ProductPurchaseAnalysisHandler<'a> {
    repo: &'a dyn PurchasingReportRepository,
}

impl<'a> ProductPurchaseAnalysisHandler<'a> {
    pub fn new(repo: &'a dyn PurchasingReportRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, range: ReportRange) -> Result<ProductPurchaseAnalysis, AppError> {
        if range.start_date > range.end_date {
            return Err(AppError::validation(
                "tanggal mulai tidak boleh setelah tanggal akhir",
            ));
        }
        self.repo
            .product_analysis(range.start_date, range.end_date, range.supplier_id)
            .await
    }
}

pub struct UnfulfilledOrdersHandler<'a> {
    repo: &'a dyn PurchasingReportRepository,
}

impl<'a> UnfulfilledOrdersHandler<'a> {
    pub fn new(repo: &'a dyn PurchasingReportRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, range: ReportRange) -> Result<UnfulfilledOrders, AppError> {
        if range.start_date > range.end_date {
            return Err(AppError::validation(
                "tanggal mulai tidak boleh setelah tanggal akhir",
            ));
        }
        self.repo
            .unfulfilled_orders(range.start_date, range.end_date, range.supplier_id)
            .await
    }
}
