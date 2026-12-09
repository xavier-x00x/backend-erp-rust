use crate::domain::goods_receipt::GoodsReceipt;
use crate::ports::goods_receipt_repository::GoodsReceiptRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct CreateGoodsReceiptCommand {
    pub purchase_order_id: Uuid,
    pub reference_number: String,
    pub warehouse_id: Uuid,
    pub received_by: Option<Uuid>,
    pub notes: Option<String>,
}

pub struct CreateGoodsReceiptHandler<'a> {
    repo: &'a dyn GoodsReceiptRepository,
}

impl<'a> CreateGoodsReceiptHandler<'a> {
    pub fn new(repo: &'a dyn GoodsReceiptRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: CreateGoodsReceiptCommand) -> Result<GoodsReceipt, AppError> {
        let receipt = GoodsReceipt::new(
            cmd.purchase_order_id,
            cmd.reference_number,
            cmd.warehouse_id,
            cmd.received_by,
            cmd.notes,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.create(&receipt).await?;

        Ok(receipt)
    }
}
