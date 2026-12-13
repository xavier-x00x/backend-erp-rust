use crate::{
    domain::stock_transfer::{STATUS_DRAFT, StockTransfer, StockTransferItem, TYPE_RETURN_DAMAGED},
    ports::stock_transfer_repository::StockTransferRepository,
};
use bigdecimal::BigDecimal;
use shared::{error::AppError, uow::UnitOfWork};
use system::ports::number_sequence_repository::NumberSequenceRepository;
use uuid::Uuid;

pub struct CreateReturnStockTransferItemInput {
    pub product_id: Uuid,
    pub qty_return: BigDecimal,
    pub expiry_date: Option<jiff::Timestamp>,
    pub batch_number: Option<String>,
    pub return_reason: Option<String>,
    pub notes: Option<String>,
}

pub struct CreateReturnStockTransferCommand {
    pub original_transfer_id: Uuid,
    pub transfer_type: Option<String>,
    pub driver_name: Option<String>,
    pub vehicle_number: Option<String>,
    pub notes: Option<String>,
    pub items: Vec<CreateReturnStockTransferItemInput>,
}

pub struct CreateReturnStockTransferHandler<'a> {
    transfer_repo: &'a dyn StockTransferRepository,
    number_seq_repo: &'a dyn NumberSequenceRepository,
}

impl<'a> CreateReturnStockTransferHandler<'a> {
    pub fn new(
        transfer_repo: &'a dyn StockTransferRepository,
        number_seq_repo: &'a dyn NumberSequenceRepository,
    ) -> Self {
        Self {
            transfer_repo,
            number_seq_repo,
        }
    }

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: CreateReturnStockTransferCommand,
    ) -> Result<StockTransfer, AppError> {
        let orig = self
            .transfer_repo
            .find_by_id(cmd.original_transfer_id)
            .await?
            .ok_or_else(|| AppError::not_found("surat jalan asal tidak ditemukan"))?;

        let now = jiff::Timestamp::now();
        let period = now.strftime("%y%m").to_string();
        let seq = self
            .number_seq_repo
            .next_number(uow, "SJR", &period)
            .await
            .unwrap_or(0);
        let return_id = Uuid::now_v7();
        let transfer_number = if seq > 0 {
            format!("SJR/{}/{:05}", period, seq)
        } else {
            format!("SJR/{}/{}", period, &return_id.to_string()[..8])
        };

        let mut return_items: Vec<StockTransferItem> = Vec::new();
        if !cmd.items.is_empty() {
            for it in &cmd.items {
                let orig_item = orig
                    .items
                    .iter()
                    .find(|o| o.product_id == it.product_id)
                    .ok_or_else(|| {
                        AppError::validation(format!(
                            "produk {} tidak ada dalam surat jalan asal",
                            it.product_id
                        ))
                    })?;
                return_items.push(StockTransferItem {
                    id: Uuid::now_v7(),
                    transfer_id: return_id,
                    product_id: orig_item.product_id,
                    product_name: orig_item.product_name.clone(),
                    uom_id: orig_item.uom_id,
                    uom_code: orig_item.uom_code.clone(),
                    qty_requested: it.qty_return.clone(),
                    qty_sent: it.qty_return.clone(),
                    qty_received: BigDecimal::from(0),
                    qty_damaged: BigDecimal::from(0),
                    qty_lost: BigDecimal::from(0),
                    qty_over: BigDecimal::from(0),
                    expiry_date: it.expiry_date,
                    batch_number: it.batch_number.clone(),
                    return_reason: it.return_reason.clone(),
                    notes: it.notes.clone(),
                    created_at: now,
                    updated_at: now,
                });
            }
        } else {
            for oi in orig.items.iter().filter(|o| o.qty_damaged > 0) {
                return_items.push(StockTransferItem {
                    id: Uuid::now_v7(),
                    transfer_id: return_id,
                    product_id: oi.product_id,
                    product_name: oi.product_name.clone(),
                    uom_id: oi.uom_id,
                    uom_code: oi.uom_code.clone(),
                    qty_requested: oi.qty_damaged.clone(),
                    qty_sent: oi.qty_damaged.clone(),
                    qty_received: BigDecimal::from(0),
                    qty_damaged: BigDecimal::from(0),
                    qty_lost: BigDecimal::from(0),
                    qty_over: BigDecimal::from(0),
                    expiry_date: None,
                    batch_number: None,
                    return_reason: Some("CACAT_PABRIK_ATAU_RUSAK_DI_JALAN".to_string()),
                    notes: Some(format!(
                        "Retur barang rusak dari Surat Jalan {}",
                        orig.transfer_number
                    )),
                    created_at: now,
                    updated_at: now,
                });
            }
        }

        if return_items.is_empty() {
            return Err(AppError::validation(
                "tidak ada barang yang memenuhi kriteria untuk diretur ke DC",
            ));
        }

        let default_notes = format!("Surat Jalan Retur ke DC untuk: {}", orig.transfer_number);
        let notes = cmd
            .notes
            .clone()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or(default_notes);

        let transfer_type = cmd
            .transfer_type
            .clone()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| TYPE_RETURN_DAMAGED.to_string());

        let mut return_transfer = StockTransfer::new_draft(
            return_id,
            transfer_number,
            orig.to_warehouse_id,
            orig.from_warehouse_id,
            now,
            cmd.driver_name,
            cmd.vehicle_number,
            Some(notes),
            return_items,
            now,
        );
        return_transfer.transfer_type = transfer_type;
        return_transfer.status = STATUS_DRAFT.to_string();
        return_transfer.parent_transfer_id = Some(orig.id);

        self.transfer_repo.create(uow, &return_transfer).await?;
        Ok(return_transfer)
    }
}
