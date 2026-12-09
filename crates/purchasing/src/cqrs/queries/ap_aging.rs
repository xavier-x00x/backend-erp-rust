use crate::ports::purchase_invoice_repository::PurchaseInvoiceRepository;
use bigdecimal::BigDecimal;
use shared::error::AppError;

pub const BUCKETS: [&str; 5] = ["current", "1-30", "31-60", "61-90", "90+"];

pub struct ApAgingQuery {
    pub as_of: jiff::civil::Date,
}

pub struct ApAgingBucket {
    pub bucket: String,
    pub total_amount: BigDecimal,
}

pub struct ApAgingHandler<'a> {
    repo: &'a dyn PurchaseInvoiceRepository,
}

impl<'a> ApAgingHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseInvoiceRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: ApAgingQuery) -> Result<Vec<ApAgingBucket>, AppError> {
        let rows = self.repo.aging(query.as_of).await?;

        let mut totals = std::collections::BTreeMap::new();
        for (bucket, total) in rows {
            totals.insert(bucket, total);
        }

        Ok(BUCKETS
            .iter()
            .map(|bucket| ApAgingBucket {
                bucket: (*bucket).to_string(),
                total_amount: totals
                    .remove(*bucket)
                    .unwrap_or_else(|| BigDecimal::from(0)),
            })
            .collect())
    }
}
