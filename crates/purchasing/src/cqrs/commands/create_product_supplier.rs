use crate::domain::product_supplier::ProductSupplier;
use crate::ports::product_supplier_repository::ProductSupplierRepository;
use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

pub struct CreateProductSupplierCommand {
    pub product_id: Uuid,
    pub supplier_id: Uuid,
    pub lead_time_days: Option<i32>,
    pub min_order_quantity: Option<BigDecimal>,
    pub preferred_price: Option<BigDecimal>,
}

pub struct CreateProductSupplierHandler<'a> {
    repo: &'a dyn ProductSupplierRepository,
}

impl<'a> CreateProductSupplierHandler<'a> {
    pub fn new(repo: &'a dyn ProductSupplierRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: CreateProductSupplierCommand,
    ) -> Result<ProductSupplier, AppError> {
        let item = ProductSupplier::new(
            cmd.product_id,
            cmd.supplier_id,
            cmd.lead_time_days,
            cmd.min_order_quantity,
            cmd.preferred_price,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.create(&item).await?;

        Ok(item)
    }
}
