use crate::{
    domain::sales_report::SalesSummaryReport, ports::sales_report_repository::SalesReportRepository,
};
use bigdecimal::BigDecimal;
use jiff::civil::Date;
use shared::{error::AppError, time_conv::date_to_sql};
use sqlx::MySqlPool;

pub struct SqlxSalesReportRepository {
    pool: MySqlPool,
}

impl SqlxSalesReportRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct SummaryRow {
    total_sales: BigDecimal,
    total_tax: BigDecimal,
    total_transactions: i64,
}

#[async_trait::async_trait]
impl SalesReportRepository for SqlxSalesReportRepository {
    async fn summary(
        &self,
        start_date: Date,
        end_date: Date,
    ) -> Result<SalesSummaryReport, AppError> {
        let row: SummaryRow = sqlx::query_as(
            "SELECT COALESCE(SUM(total_amount), 0) AS total_sales, COALESCE(SUM(tax_amount), 0) AS total_tax, CAST(COUNT(*) AS SIGNED) AS total_transactions \
             FROM pos_invoices WHERE created_at >= ? AND created_at < DATE_ADD(?, INTERVAL 1 DAY)",
        )
        .bind(date_to_sql(start_date))
        .bind(date_to_sql(end_date))
        .fetch_one(&self.pool)
        .await?;

        let total_refunds: BigDecimal = sqlx::query_scalar(
            "SELECT COALESCE(SUM(total_amount), 0) FROM pos_returns \
             WHERE created_at >= ? AND created_at < DATE_ADD(?, INTERVAL 1 DAY)",
        )
        .bind(date_to_sql(start_date))
        .bind(date_to_sql(end_date))
        .fetch_one(&self.pool)
        .await?;

        let net_sales = &row.total_sales - &total_refunds;

        Ok(SalesSummaryReport {
            start_date,
            end_date,
            total_sales: row.total_sales,
            total_tax: row.total_tax,
            total_refunds,
            net_sales,
            total_transactions: row.total_transactions,
        })
    }
}
