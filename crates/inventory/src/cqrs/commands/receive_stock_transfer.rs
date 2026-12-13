use crate::{
    domain::stock_transfer::{
        STATUS_RECEIVED, STATUS_SHIPPED, StockTransfer, StockTransferItem,
        TYPE_RETURN_DIRECT_REJECT, TYPE_RETURN_OVER, TYPE_STANDARD,
    },
    ports::{
        inventory_stock_repository::InventoryStockRepository,
        stock_transfer_repository::StockTransferRepository,
    },
};
use bigdecimal::BigDecimal;
use shared::{error::AppError, uow::UnitOfWork};
use system::ports::number_sequence_repository::NumberSequenceRepository;
use uuid::Uuid;

pub struct ReceiveStockTransferItemInput {
    pub product_id: Uuid,
    pub qty_received: BigDecimal,
    pub qty_damaged: BigDecimal,
    pub notes: Option<String>,
}

pub struct ReceiveStockTransferCommand {
    pub transfer_id: Uuid,
    pub user_id: Option<Uuid>,
    pub items: Vec<ReceiveStockTransferItemInput>,
}

pub struct ReceiveStockTransferResult {
    pub transfer: StockTransfer,
    pub return_transfer: Option<StockTransfer>,
}

pub struct ReceiveStockTransferHandler<'a> {
    transfer_repo: &'a dyn StockTransferRepository,
    stock_repo: &'a dyn InventoryStockRepository,
    number_seq_repo: &'a dyn NumberSequenceRepository,
}

impl<'a> ReceiveStockTransferHandler<'a> {
    pub fn new(
        transfer_repo: &'a dyn StockTransferRepository,
        stock_repo: &'a dyn InventoryStockRepository,
        number_seq_repo: &'a dyn NumberSequenceRepository,
    ) -> Self {
        Self {
            transfer_repo,
            stock_repo,
            number_seq_repo,
        }
    }

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: ReceiveStockTransferCommand,
    ) -> Result<ReceiveStockTransferResult, AppError> {
        // Go menolak penerimaan tanpa item (`validate:"required,min=1"`).
        if cmd.items.is_empty() {
            return Err(AppError::validation(
                "items penerimaan wajib diisi minimal satu",
            ));
        }

        let mut transfer = self
            .transfer_repo
            .find_by_id(cmd.transfer_id)
            .await?
            .ok_or_else(|| AppError::not_found("surat jalan tidak ditemukan"))?;

        if transfer.status != STATUS_SHIPPED {
            return Err(AppError::conflict(format!(
                "surat jalan status {} tidak dapat diterima (harus SHIPPED)",
                transfer.status
            )));
        }

        let mut received_map: std::collections::HashMap<
            Uuid,
            (BigDecimal, BigDecimal, Option<String>),
        > = std::collections::HashMap::new();
        for it in &cmd.items {
            received_map.insert(
                it.product_id,
                (
                    it.qty_received.clone(),
                    it.qty_damaged.clone(),
                    it.notes.clone(),
                ),
            );
        }

        let now = jiff::Timestamp::now();
        let mut direct_reject_items: Vec<StockTransferItem> = Vec::new();

        for item in transfer.items.iter_mut() {
            let (qty_received, qty_damaged, notes) = received_map
                .get(&item.product_id)
                .cloned()
                .unwrap_or((item.qty_sent.clone(), BigDecimal::from(0), None));
            item.qty_received = qty_received.clone();
            item.qty_damaged = qty_damaged.clone();
            if let Some(n) = notes {
                item.notes = Some(n);
            }
            if qty_received > item.qty_sent {
                item.qty_over = &qty_received - &item.qty_sent;
                item.qty_lost = BigDecimal::from(0);
                // deduct extra from origin
                if item.qty_over > 0 {
                    self.stock_repo
                        .deduct_stock(
                            uow,
                            transfer.from_warehouse_id,
                            item.product_id,
                            item.qty_over.clone(),
                        )
                        .await?;
                }
            } else {
                let diff = &item.qty_sent - &qty_received;
                if diff > qty_damaged {
                    item.qty_lost = diff - &qty_damaged;
                } else {
                    item.qty_lost = BigDecimal::from(0);
                }
                item.qty_over = BigDecimal::from(0);
            }

            // direct reject damaged
            if qty_damaged > 0 && transfer.transfer_type == TYPE_STANDARD {
                let reason = "DITOLAK_LANGSUNG_SAAT_BONGKAR_TRUK".to_string();
                let note = format!(
                    "Barang rusak ditolak langsung dari Surat Jalan {}",
                    transfer.transfer_number
                );
                direct_reject_items.push(StockTransferItem {
                    id: Uuid::now_v7(),
                    transfer_id: Uuid::now_v7(),
                    product_id: item.product_id,
                    product_name: item.product_name.clone(),
                    uom_id: item.uom_id,
                    uom_code: item.uom_code.clone(),
                    qty_requested: qty_damaged.clone(),
                    qty_sent: qty_damaged.clone(),
                    qty_received: BigDecimal::from(0),
                    qty_damaged: BigDecimal::from(0),
                    qty_lost: BigDecimal::from(0),
                    qty_over: BigDecimal::from(0),
                    expiry_date: None,
                    batch_number: None,
                    return_reason: Some(reason),
                    notes: Some(note),
                    created_at: now,
                    updated_at: now,
                });
            }

            if qty_received > 0 && transfer.transfer_type != TYPE_RETURN_OVER {
                let source_price = self
                    .stock_repo
                    .find_by_warehouse_and_product(transfer.from_warehouse_id, item.product_id)
                    .await?
                    .map(|s| s.average_buy_price)
                    .unwrap_or_default();
                self.stock_repo
                    .update_stock(
                        uow,
                        transfer.to_warehouse_id,
                        item.product_id,
                        qty_received.clone(),
                        source_price,
                    )
                    .await?;
            }
        }

        transfer.status = STATUS_RECEIVED.to_string();
        transfer.received_at = Some(now);
        transfer.received_by_id = cmd.user_id;
        transfer.updated_at = now;

        self.transfer_repo.update(uow, &transfer).await?;

        // auto-create return transfer for direct reject
        let mut return_transfer: Option<StockTransfer> = None;
        if !direct_reject_items.is_empty() {
            let period = now.strftime("%y%m").to_string();
            let seq = self
                .number_seq_repo
                .next_number(uow, "SJR", &period)
                .await
                .unwrap_or(0);
            let return_id = Uuid::now_v7();
            let sjr_number = if seq > 0 {
                format!("SJR/{}/{:05}", period, seq)
            } else {
                format!("SJR/{}/{}", period, &return_id.to_string()[..8])
            };
            for item in &mut direct_reject_items {
                item.transfer_id = return_id;
            }
            let sjr_notes = format!(
                "Surat Jalan Retur Otomatis (Tolak di Tempat) untuk: {}",
                transfer.transfer_number
            );
            let mut rt = StockTransfer::new_draft(
                return_id,
                sjr_number,
                transfer.to_warehouse_id,
                transfer.from_warehouse_id,
                now,
                transfer.driver_name.clone(),
                transfer.vehicle_number.clone(),
                Some(sjr_notes),
                direct_reject_items,
                now,
            );
            rt.transfer_type = TYPE_RETURN_DIRECT_REJECT.to_string();
            rt.status = STATUS_SHIPPED.to_string();
            rt.shipped_at = Some(now);
            rt.shipped_by_id = cmd.user_id;
            rt.parent_transfer_id = Some(transfer.id);
            self.transfer_repo.create(uow, &rt).await?;
            return_transfer = Some(rt);
        }

        Ok(ReceiveStockTransferResult {
            transfer,
            return_transfer,
        })
    }
}
