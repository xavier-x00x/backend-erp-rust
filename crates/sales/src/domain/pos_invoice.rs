//! Entity `PosInvoice` dan aturan bisnisnya.
//!
//! Semua nominal dihitung di server dari harga produk, bukan dari klien.
//! Diskon tidak boleh melebihi subtotal dan total invoice harus lebih dari nol.
//! Status invoice POS saat dibuat selalu `PAID`, sama seperti Go.

use bigdecimal::{BigDecimal, Signed, Zero};
use jiff::Timestamp;
use uuid::Uuid;

/// Status invoice setelah dibayar di POS.
pub const STATUS_PAID: &str = "PAID";
/// Status invoice yang sudah dibatalkan.
pub const STATUS_VOID: &str = "void";
/// Panjang maksimum metode pembayaran, sama dengan `pos_invoices.payment_method`.
pub const MAX_PAYMENT_METHOD_LEN: usize = 50;
/// Panjang maksimum alasan void, sama dengan `pos_invoices.void_reason`.
pub const MAX_VOID_REASON_LEN: usize = 255;

/// Satu baris barang pada invoice POS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PosInvoiceItem {
    pub id: Uuid,
    pub pos_invoice_id: Uuid,
    pub product_id: Uuid,
    pub quantity: BigDecimal,
    pub unit_price: BigDecimal,
    pub total_price: BigDecimal,
}

impl PosInvoiceItem {
    /// Membuat satu baris. `total_price` dihitung dari harga satuan × jumlah.
    pub fn new(
        pos_invoice_id: Uuid,
        product_id: Uuid,
        quantity: BigDecimal,
        unit_price: BigDecimal,
    ) -> Result<Self, PosInvoiceError> {
        if quantity < 1 {
            return Err(PosInvoiceError::InvalidQuantity);
        }
        if unit_price.is_negative() {
            return Err(PosInvoiceError::NegativeUnitPrice);
        }
        let total_price = &unit_price * &quantity;

        Ok(Self {
            id: Uuid::now_v7(),
            pos_invoice_id,
            product_id,
            quantity,
            unit_price,
            total_price,
        })
    }
}

/// Baris yang diminta pemanggil: produk, jumlah, dan harga dari server.
#[derive(Debug, Clone)]
pub struct NewInvoiceItem {
    pub product_id: Uuid,
    pub quantity: BigDecimal,
    pub unit_price: BigDecimal,
}

/// Invoice penjualan POS beserta totalnya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PosInvoice {
    pub id: Uuid,
    pub pos_session_id: Uuid,
    pub store_id: Option<Uuid>,
    pub customer_id: Option<Uuid>,
    pub server_user_id: Option<Uuid>,
    pub subtotal: BigDecimal,
    pub discount_amount: BigDecimal,
    pub tax_amount: BigDecimal,
    pub total_amount: BigDecimal,
    pub payment_method: Option<String>,
    pub status: String,
    pub is_z_closed: bool,
    pub voided_by_id: Option<Uuid>,
    pub void_reason: Option<String>,
    pub voided_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

impl PosInvoice {
    /// Benar bila invoice dibayar tunai sehingga kas laci bertambah atau
    /// berkurang saat retur.
    pub fn is_cash(&self) -> bool {
        self.payment_method
            .as_deref()
            .is_some_and(|method| method.eq_ignore_ascii_case("CASH"))
    }

    /// Membuat invoice dan barisnya sekaligus.
    ///
    /// Total dihitung di server: subtotal − diskon + pajak. Kesalahan aturan
    /// bisnis (baris kosong, diskon terlalu besar, total nol) ditolak di sini.
    #[allow(clippy::too_many_arguments)]
    pub fn build(
        pos_session_id: Uuid,
        customer_id: Option<Uuid>,
        server_user_id: Option<Uuid>,
        payment_method: Option<String>,
        discount_amount: BigDecimal,
        tax_amount: BigDecimal,
        items: Vec<NewInvoiceItem>,
    ) -> Result<(Self, Vec<PosInvoiceItem>), PosInvoiceError> {
        if items.is_empty() {
            return Err(PosInvoiceError::EmptyItems);
        }

        let id = Uuid::now_v7();
        let mut lines = Vec::with_capacity(items.len());
        let mut subtotal = BigDecimal::from(0);
        for item in items {
            let line = PosInvoiceItem::new(id, item.product_id, item.quantity, item.unit_price)?;
            subtotal += line.total_price.clone();
            lines.push(line);
        }

        if discount_amount.is_negative() {
            return Err(PosInvoiceError::NegativeDiscount);
        }
        if discount_amount > subtotal {
            return Err(PosInvoiceError::DiscountTooLarge);
        }
        if tax_amount.is_negative() {
            return Err(PosInvoiceError::NegativeTax);
        }
        let total_amount = &subtotal - &discount_amount + &tax_amount;
        if total_amount.is_zero() || total_amount.is_negative() {
            return Err(PosInvoiceError::EmptyTotal);
        }

        let payment_method = match payment_method {
            Some(value) => {
                let value = value.trim().to_string();
                if value.chars().count() > MAX_PAYMENT_METHOD_LEN {
                    return Err(PosInvoiceError::PaymentMethodTooLong);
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
                server_user_id,
                subtotal,
                discount_amount,
                tax_amount,
                total_amount,
                payment_method,
                status: STATUS_PAID.to_string(),
                is_z_closed: false,
                voided_by_id: None,
                void_reason: None,
                voided_at: None,
                created_at: Timestamp::now(),
            },
            lines,
        ))
    }
}

/// Kesalahan aturan bisnis invoice POS.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PosInvoiceError {
    #[error("invoice minimal punya satu baris")]
    EmptyItems,
    #[error("jumlah barang minimal 1")]
    InvalidQuantity,
    #[error("harga satuan tidak boleh negatif")]
    NegativeUnitPrice,
    #[error("diskon tidak boleh negatif")]
    NegativeDiscount,
    #[error("diskon tidak boleh melebihi subtotal")]
    DiscountTooLarge,
    #[error("pajak tidak boleh negatif")]
    NegativeTax,
    #[error("total invoice harus lebih dari nol")]
    EmptyTotal,
    #[error("metode pembayaran maksimal {MAX_PAYMENT_METHOD_LEN} karakter")]
    PaymentMethodTooLong,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn money(value: &str) -> BigDecimal {
        BigDecimal::from_str(value).expect("desimal valid")
    }

    fn item(quantity: i32, price: &str) -> NewInvoiceItem {
        NewInvoiceItem {
            product_id: Uuid::now_v7(),
            quantity: BigDecimal::from(quantity),
            unit_price: money(price),
        }
    }

    fn build(
        discount: &str,
        tax: &str,
        items: Vec<NewInvoiceItem>,
    ) -> Result<(PosInvoice, Vec<PosInvoiceItem>), PosInvoiceError> {
        PosInvoice::build(
            Uuid::now_v7(),
            None,
            None,
            Some("CASH".into()),
            money(discount),
            money(tax),
            items,
        )
    }

    #[test]
    fn total_dihitung_di_server() {
        let (invoice, lines) =
            build("2000.00", "1000.00", vec![item(2, "10000.00")]).expect("data valid");

        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].total_price, money("20000.00"));
        assert_eq!(invoice.subtotal, money("20000.00"));
        assert_eq!(invoice.total_amount, money("19000.00"));
        assert_eq!(invoice.status, STATUS_PAID);
        assert!(!invoice.is_z_closed);
    }

    #[test]
    fn invoice_menolak_baris_kosong() {
        let err = build("0.00", "0.00", vec![]).expect_err("baris kosong harus ditolak");

        assert_eq!(err, PosInvoiceError::EmptyItems);
    }

    #[test]
    fn invoice_menolak_diskon_melebihi_subtotal() {
        let err =
            build("20001.00", "0.00", vec![item(2, "10000.00")]).expect_err("diskon harus ditolak");

        assert_eq!(err, PosInvoiceError::DiscountTooLarge);
    }

    #[test]
    fn invoice_menolak_jumlah_nol() {
        let err =
            build("0.00", "0.00", vec![item(0, "10000.00")]).expect_err("jumlah nol harus ditolak");

        assert_eq!(err, PosInvoiceError::InvalidQuantity);
    }

    #[test]
    fn invoice_menolak_total_nol() {
        let err = build("10000.00", "0.00", vec![item(1, "10000.00")])
            .expect_err("total nol harus ditolak");

        assert_eq!(err, PosInvoiceError::EmptyTotal);
    }
}
