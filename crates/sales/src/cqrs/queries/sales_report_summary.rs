use crate::{
    domain::sales_report::SalesSummaryReport, ports::sales_report_repository::SalesReportRepository,
};
use jiff::civil::Date;
use shared::error::AppError;

pub struct SalesSummaryQuery {
    pub start_date: Date,
    pub end_date: Date,
}

pub struct GetSalesSummaryHandler<'a> {
    repo: &'a dyn SalesReportRepository,
}

impl<'a> GetSalesSummaryHandler<'a> {
    pub fn new(repo: &'a dyn SalesReportRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: SalesSummaryQuery) -> Result<SalesSummaryReport, AppError> {
        if query.start_date > query.end_date {
            return Err(AppError::validation(
                "tanggal mulai tidak boleh setelah tanggal akhir",
            ));
        }
        self.repo.summary(query.start_date, query.end_date).await
    }
}
