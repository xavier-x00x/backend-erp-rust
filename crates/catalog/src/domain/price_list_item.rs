//! Entity `PriceListItem` dan aturan bisnisnya.

use bigdecimal::BigDecimal;
use jiff::Timestamp;
use uuid::Uuid;

/// Item harga pada suatu daftar harga.
#[derive(Debug, Clone, PartialEq)]
pub struct PriceListItem {
    pub id: Uuid,
    pub price_list_id: Uuid,
    pub product_id: Uuid,
    pub price: BigDecimal,
    pub valid_from: Option<Timestamp>,
    pub valid_until: Option<Timestamp>,
    pub created_at: Timestamp,
}

impl PriceListItem {
    /// Membuat item harga baru.
    pub fn new(
        price_list_id: Uuid,
        product_id: Uuid,
        price: BigDecimal,
        valid_from: Option<Timestamp>,
        valid_until: Option<Timestamp>,
    ) -> Result<Self, PriceListItemError> {
        if price < 0 {
            return Err(PriceListItemError::NegativePrice);
        }

        if let (Some(from), Some(until)) = (valid_from, valid_until)
            && from > until
        {
            return Err(PriceListItemError::InvalidPeriod);
        }

        Ok(Self {
            id: Uuid::now_v7(),
            price_list_id,
            product_id,
            price,
            valid_from,
            valid_until,
            created_at: Timestamp::now(),
        })
    }
}

/// Kesalahan aturan bisnis item harga.
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum PriceListItemError {
    #[error("harga tidak boleh negatif")]
    NegativePrice,
    #[error("periode berlaku tidak valid")]
    InvalidPeriod,
}

#[cfg(test)]
mod tests {
    use super::*;
    use bigdecimal::BigDecimal;
    use jiff::Timestamp;
    use std::str::FromStr;

    #[test]
    fn price_list_item_baru_valid() {
        let item = PriceListItem::new(
            Uuid::now_v7(),
            Uuid::now_v7(),
            BigDecimal::from_str("10000.50").expect("desimal valid"),
            None,
            None,
        )
        .expect("data valid");

        assert!(item.price > 0);
    }

    #[test]
    fn price_list_item_menolak_harga_negatif() {
        let err = PriceListItem::new(
            Uuid::now_v7(),
            Uuid::now_v7(),
            BigDecimal::from(-1),
            None,
            None,
        )
        .expect_err("harga negatif harus ditolak");

        assert_eq!(err, PriceListItemError::NegativePrice);
    }

    #[test]
    fn price_list_item_menolak_periode_terbalik() {
        let from = Timestamp::from_str("2026-01-02T00:00:00Z").expect("timestamp valid");
        let until = Timestamp::from_str("2026-01-01T00:00:00Z").expect("timestamp valid");

        let err = PriceListItem::new(
            Uuid::now_v7(),
            Uuid::now_v7(),
            BigDecimal::from(10),
            Some(from),
            Some(until),
        )
        .expect_err("periode terbalik harus ditolak");

        assert_eq!(err, PriceListItemError::InvalidPeriod);
    }
}
