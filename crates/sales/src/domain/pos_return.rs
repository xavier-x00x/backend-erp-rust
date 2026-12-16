//! Entity `PosReturn` dan aturan bisnisnya.
//!
//! Retur langsung diposting saat dibuat (`status = posted`): stok kembali,
//! jurnal pembalik dibuat, dan kas sesi disesuaikan. Nominal refund dihitung
//! di server dari harga satuan invoice, bukan dari klien.

use bigdecimal::{BigDecimal, Signed, Zero};
use jiff::Timestamp;
use uuid::Uuid;

/// Status retur setelah dibuat dan diposting.
pub const STATUS_POSTED: &str = "posted";
/// Panjang maksimum alasan retur (kolom `TEXT`, dibatasi untuk pesan jelas).
pub const MAX_REASON_LEN: usize = 1000;

/// Satu baris barang yang dikembalikan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PosReturnItem {
    pub id: Uuid,
    pub pos_return_id: Uuid,
    pub product_id: Uuid,
    pub quantity: BigDecimal,
    pub refund_amount: BigDecimal,
}

impl PosReturnItem {
    /// Membuat satu baris retur dengan refund yang sudah dialokasikan server.
    pub fn new(
        pos_return_id: Uuid,
        product_id: Uuid,
        quantity: BigDecimal,
        refund_amount: BigDecimal,
    ) -> Result<Self, PosReturnError> {
        if quantity < 1 {
            return Err(PosReturnError::InvalidQuantity);
        }
        if refund_amount.is_negative() {
            return Err(PosReturnError::NegativeRefund);
        }

        Ok(Self {
            id: Uuid::now_v7(),
            pos_return_id,
            product_id,
            quantity,
            refund_amount,
        })
    }
}

/// Baris retur dengan refund yang sudah dihitung handler dari nominal invoice.
#[derive(Debug, Clone)]
pub struct NewReturnItem {
    pub product_id: Uuid,
    pub quantity: BigDecimal,
    pub refund_amount: BigDecimal,
}

/// Retur penjualan POS beserta total refund.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PosReturn {
    pub id: Uuid,
    pub pos_session_id: Uuid,
    pub store_id: Option<Uuid>,
    pub customer_id: Option<Uuid>,
    pub pos_invoice_id: Uuid,
    pub reason: Option<String>,
    pub total_amount: BigDecimal,
    pub status: String,
    pub created_at: Timestamp,
}

impl PosReturn {
    /// Membuat retur dan barisnya sekaligus.
    ///
    /// Total refund dijumlahkan dari baris. Retur tanpa barang atau tanpa
    /// nominal ditolak agar tidak ada jurnal nol.
    pub fn build(
        pos_session_id: Uuid,
        customer_id: Option<Uuid>,
        pos_invoice_id: Uuid,
        reason: Option<String>,
        items: Vec<NewReturnItem>,
    ) -> Result<(Self, Vec<PosReturnItem>), PosReturnError> {
        if items.is_empty() {
            return Err(PosReturnError::EmptyItems);
        }

        let id = Uuid::now_v7();
        let mut lines = Vec::with_capacity(items.len());
        let mut total_amount = BigDecimal::from(0);
        for item in items {
            let line = PosReturnItem::new(id, item.product_id, item.quantity, item.refund_amount)?;
            total_amount += line.refund_amount.clone();
            lines.push(line);
        }
        if total_amount.is_zero() || total_amount.is_negative() {
            return Err(PosReturnError::EmptyTotal);
        }

        let reason = match reason {
            Some(value) => {
                let value = value.trim().to_string();
                if value.chars().count() > MAX_REASON_LEN {
                    return Err(PosReturnError::ReasonTooLong);
                }
                Some(value).filter(|value| !value.is_empty())
            }
            None => None,
        };

        Ok((
            Self {
                id,
                pos_session_id,
                store_id: None,
                customer_id,
                pos_invoice_id,
                reason,
                total_amount,
                status: STATUS_POSTED.to_string(),
                created_at: Timestamp::now(),
            },
            lines,
        ))
    }
}

/// Kesalahan aturan bisnis retur POS.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PosReturnError {
    #[error("retur minimal punya satu baris")]
    EmptyItems,
    #[error("jumlah retur minimal 1")]
    InvalidQuantity,
    #[error("nominal refund tidak boleh negatif")]
    NegativeRefund,
    #[error("total retur harus lebih dari nol")]
    EmptyTotal,
    #[error("alasan retur maksimal {MAX_REASON_LEN} karakter")]
    ReasonTooLong,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn money(value: &str) -> BigDecimal {
        BigDecimal::from_str(value).expect("desimal valid")
    }

    #[test]
    fn total_refund_dijumlahkan_dari_baris() {
        let (retur, lines) = PosReturn::build(
            Uuid::now_v7(),
            None,
            Uuid::now_v7(),
            Some("  rusak  ".into()),
            vec![
                NewReturnItem {
                    product_id: Uuid::now_v7(),
                    quantity: BigDecimal::from(2),
                    refund_amount: money("18000.00"),
                },
                NewReturnItem {
                    product_id: Uuid::now_v7(),
                    quantity: BigDecimal::from(1),
                    refund_amount: money("4500.00"),
                },
            ],
        )
        .expect("data valid");

        assert_eq!(lines.len(), 2);
        assert_eq!(retur.total_amount, money("22500.00"));
        assert_eq!(retur.reason.as_deref(), Some("rusak"));
        assert_eq!(retur.status, STATUS_POSTED);
    }

    #[test]
    fn retur_menolak_baris_kosong() {
        let err = PosReturn::build(Uuid::now_v7(), None, Uuid::now_v7(), None, vec![])
            .expect_err("baris kosong harus ditolak");

        assert_eq!(err, PosReturnError::EmptyItems);
    }

    #[test]
    fn retur_menolak_jumlah_nol() {
        let err = PosReturn::build(
            Uuid::now_v7(),
            None,
            Uuid::now_v7(),
            None,
            vec![NewReturnItem {
                product_id: Uuid::now_v7(),
                quantity: BigDecimal::from(0),
                refund_amount: money("10000.00"),
            }],
        )
        .expect_err("jumlah nol harus ditolak");

        assert_eq!(err, PosReturnError::InvalidQuantity);
    }
}
