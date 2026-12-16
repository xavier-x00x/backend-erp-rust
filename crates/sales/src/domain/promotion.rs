//! Entity `Promotion` dan aturan bisnisnya.
//!
//! Promo dinonaktifkan (`is_active = false`), bukan dihapus, agar riwayat
//! pemakaian tetap utuh. Kesalahan aturan bisnis diwakili [`PromotionError`]
//! dan diterjemahkan menjadi `AppError` di lapisan cqrs.

use bigdecimal::{BigDecimal, Signed};
use jiff::Timestamp;
use std::collections::HashSet;
use uuid::Uuid;

/// Panjang maksimum kode promo, sama dengan kolom `promotions.code`.
pub const MAX_CODE_LEN: usize = 100;
/// Panjang maksimum nama promo, sama dengan kolom `promotions.name`.
pub const MAX_NAME_LEN: usize = 255;

/// Periode reset limit per pelanggan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LimitResetPeriod {
    Daily,
}

impl LimitResetPeriod {
    pub fn parse(value: &str) -> Result<Self, PromotionError> {
        match value.trim().to_lowercase().as_str() {
            "daily" => Ok(Self::Daily),
            _ => Err(PromotionError::InvalidLimitResetPeriod),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Daily => "daily",
        }
    }
}

/// Tipe promo yang didukung.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromotionType {
    Percentage,
    FixedAmount,
    BuyXGetY,
}

impl PromotionType {
    pub fn parse(value: &str) -> Result<Self, PromotionError> {
        match value.trim().to_lowercase().as_str() {
            "percentage" => Ok(Self::Percentage),
            "fixed_amount" => Ok(Self::FixedAmount),
            "buy_x_get_y" => Ok(Self::BuyXGetY),
            _ => Err(PromotionError::InvalidType),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Percentage => "percentage",
            Self::FixedAmount => "fixed_amount",
            Self::BuyXGetY => "buy_x_get_y",
        }
    }
}

/// Promo yang dapat dipakai pada invoice POS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Promotion {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub store_id: Option<Uuid>,
    pub promotion_type: PromotionType,
    pub value: BigDecimal,
    pub start_date: Timestamp,
    pub end_date: Timestamp,
    pub is_active: bool,
    pub usage_limit: Option<i32>,
    pub times_used: i32,
    pub priority: i32,
    pub is_stackable: bool,
    pub apply_multiple: bool,
    pub max_applications: Option<i32>,
    pub limit_per_customer: Option<i32>,
    pub limit_reset_period: Option<LimitResetPeriod>,
    pub sponsor_supplier_id: Option<Uuid>,
    pub supplier_funding_pct: BigDecimal,
    pub product_ids: Vec<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Promotion {
    /// Membuat promo baru.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        code: impl Into<String>,
        name: impl Into<String>,
        description: Option<String>,
        promotion_type: PromotionType,
        value: BigDecimal,
        start_date: Timestamp,
        end_date: Timestamp,
        is_active: bool,
        usage_limit: Option<i32>,
        limit_per_customer: Option<i32>,
        limit_reset_period: Option<LimitResetPeriod>,
        sponsor_supplier_id: Option<Uuid>,
        supplier_funding_pct: BigDecimal,
        product_ids: Vec<Uuid>,
    ) -> Result<Self, PromotionError> {
        let now = Timestamp::now();
        let mut promotion = Self {
            id: Uuid::now_v7(),
            code: String::new(),
            name: String::new(),
            description: None,
            store_id: None,
            promotion_type,
            value: BigDecimal::from(0),
            start_date,
            end_date,
            is_active,
            usage_limit: None,
            times_used: 0,
            priority: 0,
            is_stackable: false,
            apply_multiple: false,
            max_applications: None,
            limit_per_customer: None,
            limit_reset_period: None,
            sponsor_supplier_id: None,
            supplier_funding_pct: BigDecimal::from(0),
            product_ids: Vec::new(),
            created_at: now,
            updated_at: now,
        };
        promotion.update(
            code,
            name,
            description,
            promotion_type,
            value,
            start_date,
            end_date,
            is_active,
            usage_limit,
            None,
            limit_per_customer,
            limit_reset_period,
            sponsor_supplier_id,
            supplier_funding_pct,
            product_ids,
        )?;

        Ok(promotion)
    }

    /// Memperbarui data promo.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        code: impl Into<String>,
        name: impl Into<String>,
        description: Option<String>,
        promotion_type: PromotionType,
        value: BigDecimal,
        start_date: Timestamp,
        end_date: Timestamp,
        is_active: bool,
        usage_limit: Option<i32>,
        times_used: Option<i32>,
        limit_per_customer: Option<i32>,
        limit_reset_period: Option<LimitResetPeriod>,
        sponsor_supplier_id: Option<Uuid>,
        supplier_funding_pct: BigDecimal,
        product_ids: Vec<Uuid>,
    ) -> Result<(), PromotionError> {
        let code = normalize_required(
            code.into().as_str(),
            MAX_CODE_LEN,
            PromotionError::EmptyCode,
            PromotionError::CodeTooLong,
        )?;
        let name = normalize_required(
            name.into().as_str(),
            MAX_NAME_LEN,
            PromotionError::EmptyName,
            PromotionError::NameTooLong,
        )?;
        let description = normalize_optional(description);

        if value.is_negative() {
            return Err(PromotionError::NegativeValue);
        }
        if promotion_type == PromotionType::Percentage && value > 100 {
            return Err(PromotionError::PercentageTooHigh);
        }
        if end_date <= start_date {
            return Err(PromotionError::InvalidPeriod);
        }
        if let Some(limit) = usage_limit
            && limit < 0
        {
            return Err(PromotionError::InvalidUsageLimit);
        }
        if let Some(limit) = limit_per_customer
            && limit < 0
        {
            return Err(PromotionError::InvalidLimitPerCustomer);
        }
        if supplier_funding_pct.is_negative() || supplier_funding_pct > 100 {
            return Err(PromotionError::InvalidSupplierFundingPct);
        }
        if let Some(times_used) = times_used {
            if times_used < 0 {
                return Err(PromotionError::InvalidTimesUsed);
            }
            if let Some(limit) = usage_limit
                && times_used > limit
            {
                return Err(PromotionError::QuotaExceeded);
            }
            self.times_used = times_used;
        }
        if let Some(limit) = usage_limit
            && self.times_used > limit
        {
            return Err(PromotionError::QuotaExceeded);
        }

        // Deduplikasi produk sambil mempertahankan urutan masukan.
        let mut seen = HashSet::new();
        let product_ids: Vec<Uuid> = product_ids
            .into_iter()
            .filter(|id| seen.insert(*id))
            .collect();

        self.code = code;
        self.name = name;
        self.description = description;
        self.promotion_type = promotion_type;
        self.value = value;
        self.start_date = start_date;
        self.end_date = end_date;
        self.is_active = is_active;
        self.usage_limit = usage_limit;
        self.limit_per_customer = limit_per_customer;
        self.limit_reset_period = limit_reset_period;
        self.sponsor_supplier_id = sponsor_supplier_id;
        self.supplier_funding_pct = supplier_funding_pct;
        self.product_ids = product_ids;
        self.updated_at = Timestamp::now();

        Ok(())
    }

    /// Mengatur aturan penerapan promo pada invoice.
    pub fn set_rules(
        &mut self,
        priority: i32,
        is_stackable: bool,
        apply_multiple: bool,
        max_applications: Option<i32>,
    ) -> Result<(), PromotionError> {
        if let Some(limit) = max_applications
            && limit < 1
        {
            return Err(PromotionError::InvalidMaxApplications);
        }
        self.priority = priority;
        self.is_stackable = is_stackable;
        self.apply_multiple = apply_multiple;
        self.max_applications = max_applications;
        self.updated_at = Timestamp::now();
        Ok(())
    }

    /// Menonaktifkan promo tanpa menghapus barisnya.
    pub fn deactivate(&mut self) {
        self.is_active = false;
        self.updated_at = Timestamp::now();
    }
}

fn normalize_required(
    value: &str,
    max: usize,
    empty: PromotionError,
    too_long: PromotionError,
) -> Result<String, PromotionError> {
    let value = value.trim().to_string();
    if value.is_empty() {
        return Err(empty);
    }
    if value.chars().count() > max {
        return Err(too_long);
    }
    Ok(value)
}

fn normalize_optional(value: Option<String>) -> Option<String> {
    value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PromotionError {
    #[error("kode promo wajib diisi")]
    EmptyCode,
    #[error("kode promo maksimal {MAX_CODE_LEN} karakter")]
    CodeTooLong,
    #[error("nama promo wajib diisi")]
    EmptyName,
    #[error("nama promo maksimal {MAX_NAME_LEN} karakter")]
    NameTooLong,
    #[error("tipe promo tidak dikenal")]
    InvalidType,
    #[error("nilai promo tidak boleh negatif")]
    NegativeValue,
    #[error("persentase promo tidak boleh lebih dari 100")]
    PercentageTooHigh,
    #[error("periode promo tidak valid")]
    InvalidPeriod,
    #[error("batas penggunaan tidak valid")]
    InvalidUsageLimit,
    #[error("jumlah pemakaian tidak valid")]
    InvalidTimesUsed,
    #[error("kuota promo sudah habis")]
    QuotaExceeded,
    #[error("batas per pelanggan promo tidak valid")]
    InvalidLimitPerCustomer,
    #[error("periode reset limit promo tidak valid")]
    InvalidLimitResetPeriod,
    #[error("persentase beban supplier promo tidak valid")]
    InvalidSupplierFundingPct,
    #[error("batas penerapan promo tidak valid")]
    InvalidMaxApplications,
}

#[cfg(test)]
mod tests {
    use super::*;
    use bigdecimal::BigDecimal;
    use jiff::Timestamp;
    use std::str::FromStr;

    fn ts(value: &str) -> Timestamp {
        Timestamp::from_str(value).expect("timestamp valid")
    }

    #[test]
    fn promotion_baru_valid() {
        let promo = Promotion::new(
            "  PROMO-1  ",
            "  Diskon 10%  ",
            Some("  deskripsi  ".into()),
            PromotionType::Percentage,
            BigDecimal::from(10),
            ts("2026-01-01T00:00:00Z"),
            ts("2026-12-31T23:59:59Z"),
            true,
            Some(5),
            None,
            None,
            None,
            BigDecimal::from(0),
            vec![Uuid::now_v7(), Uuid::now_v7()],
        )
        .expect("promo valid");

        assert_eq!(promo.code, "PROMO-1");
        assert_eq!(promo.name, "Diskon 10%");
        assert_eq!(promo.description.as_deref(), Some("deskripsi"));
        assert_eq!(promo.product_ids.len(), 2);
        assert!(promo.is_active);
    }

    #[test]
    fn promotion_menolak_periode_terbalik() {
        let err = Promotion::new(
            "P1",
            "Promo",
            None,
            PromotionType::FixedAmount,
            BigDecimal::from(1000),
            ts("2026-12-31T00:00:00Z"),
            ts("2026-01-01T00:00:00Z"),
            true,
            None,
            None,
            None,
            None,
            BigDecimal::from(0),
            vec![],
        )
        .expect_err("periode terbalik harus ditolak");

        assert_eq!(err, PromotionError::InvalidPeriod);
    }

    #[test]
    fn promotion_menolak_kuota_terlampaui() {
        let err = Promotion::new(
            "P1",
            "Promo",
            None,
            PromotionType::FixedAmount,
            BigDecimal::from(1000),
            ts("2026-01-01T00:00:00Z"),
            ts("2026-12-31T23:59:59Z"),
            true,
            Some(2),
            None,
            None,
            None,
            BigDecimal::from(0),
            vec![],
        )
        .and_then(|mut promo| {
            promo.update(
                promo.code.clone(),
                promo.name.clone(),
                None,
                promo.promotion_type,
                promo.value.clone(),
                promo.start_date,
                promo.end_date,
                true,
                Some(2),
                Some(3),
                None,
                None,
                None,
                BigDecimal::from(0),
                vec![],
            )
        })
        .expect_err("kuota terlampaui harus ditolak");

        assert_eq!(err, PromotionError::QuotaExceeded);
    }

    #[test]
    fn promotion_menolak_penurunan_kuota_di_bawah_pemakaian() {
        let mut promo = Promotion::new(
            "P1",
            "Promo",
            None,
            PromotionType::FixedAmount,
            BigDecimal::from(1000),
            ts("2026-01-01T00:00:00Z"),
            ts("2026-12-31T23:59:59Z"),
            true,
            Some(5),
            None,
            None,
            None,
            BigDecimal::from(0),
            vec![],
        )
        .expect("promo valid");
        promo.times_used = 3;

        let err = promo
            .update(
                promo.code.clone(),
                promo.name.clone(),
                None,
                promo.promotion_type,
                promo.value.clone(),
                promo.start_date,
                promo.end_date,
                true,
                Some(2),
                None,
                None,
                None,
                None,
                BigDecimal::from(0),
                vec![],
            )
            .expect_err("kuota turun di bawah pemakaian harus ditolak");

        assert_eq!(err, PromotionError::QuotaExceeded);
    }

    #[test]
    fn promotion_menonaktifkan_dirinya() {
        let mut promo = Promotion::new(
            "P1",
            "Promo",
            None,
            PromotionType::FixedAmount,
            BigDecimal::from(1000),
            ts("2026-01-01T00:00:00Z"),
            ts("2026-12-31T23:59:59Z"),
            true,
            None,
            None,
            None,
            None,
            BigDecimal::from(0),
            vec![],
        )
        .expect("promo valid");

        promo.deactivate();
        assert!(!promo.is_active);
    }
}
