//! Command menyetujui penerimaan yang melebihi jumlah pesanan.
//!
//! PIN diperiksa modul identity lebih dulu. Setelah disetujui, penerimaan itu
//! boleh berisi baris dengan jumlah di atas sisa pesanan.

use crate::{
    domain::goods_receipt::GoodsReceipt,
    ports::{goods_receipt_repository::GoodsReceiptRepository, pin_verifier::PinVerifier},
};
use shared::error::AppError;
use uuid::Uuid;

/// Niat menyetujui over-receive dengan PIN approver.
pub struct ApproveOverReceiveCommand {
    pub receipt_id: Uuid,
    pub approver_id: Uuid,
    pub pin: String,
}

/// Penanganan command persetujuan over-receive.
pub struct ApproveOverReceiveHandler<'a> {
    receipts: &'a dyn GoodsReceiptRepository,
    pins: &'a dyn PinVerifier,
}

impl<'a> ApproveOverReceiveHandler<'a> {
    pub fn new(receipts: &'a dyn GoodsReceiptRepository, pins: &'a dyn PinVerifier) -> Self {
        Self { receipts, pins }
    }

    /// PIN salah menghentikan proses sebelum data penerimaan berubah.
    pub async fn handle(&self, cmd: ApproveOverReceiveCommand) -> Result<GoodsReceipt, AppError> {
        self.pins.verify(cmd.approver_id, &cmd.pin).await?;

        self.receipts
            .approve_over_receive(cmd.receipt_id, cmd.approver_id)
            .await
    }
}
