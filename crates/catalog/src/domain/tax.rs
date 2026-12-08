//! Entity `Tax` dan aturan bisnisnya.

use bigdecimal::BigDecimal;
use jiff::Timestamp;
use uuid::Uuid;

/// Panjang maksimum kode pajak, sama dengan kolom `taxes.code VARCHAR(50)`.
pub const MAX_CODE_LEN: usize = 50;

/// Panjang maksimum nama pajak, sama dengan kolom `taxes.name VARCHAR(255)`.
pub const MAX_NAME_LEN: usize = 255;

/// Pajak. `is_active = false` berarti dinonaktifkan, bukan dihapus.
#[derive(Debug, Clone, PartialEq)]
pub struct Tax {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub rate: BigDecimal,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Tax {
    /// Membuat pajak baru yang langsung aktif.
    pub fn new(
        code: impl Into<String>,
        name: impl Into<String>,
        rate: BigDecimal,
    ) -> Result<Self, TaxError> {
        let code = code.into().trim().to_string();
        if code.is_empty() {
            return Err(TaxError::EmptyCode);
        }
        if code.chars().count() > MAX_CODE_LEN {
            return Err(TaxError::CodeTooLong);
        }

        let name = name.into().trim().to_string();
        if name.is_empty() {
            return Err(TaxError::EmptyName);
        }
        if name.chars().count() > MAX_NAME_LEN {
            return Err(TaxError::NameTooLong);
        }

        if rate < 0 {
            return Err(TaxError::NegativeRate);
        }

        let now = Timestamp::now();

        Ok(Self {
            id: Uuid::now_v7(),
            code,
            name,
            rate,
            is_active: true,
            created_at: now,
            updated_at: now,
        })
    }

    /// Menonaktifkan pajak tanpa menghapus barisnya.
    pub fn deactivate(&mut self) {
        self.is_active = false;
        self.updated_at = Timestamp::now();
    }

    /// Memperbarui data pajak.
    pub fn update(
        &mut self,
        code: impl Into<String>,
        name: impl Into<String>,
        rate: BigDecimal,
        is_active: bool,
    ) -> Result<(), TaxError> {
        let code = code.into().trim().to_string();
        if code.is_empty() {
            return Err(TaxError::EmptyCode);
        }
        if code.chars().count() > MAX_CODE_LEN {
            return Err(TaxError::CodeTooLong);
        }

        let name = name.into().trim().to_string();
        if name.is_empty() {
            return Err(TaxError::EmptyName);
        }
        if name.chars().count() > MAX_NAME_LEN {
            return Err(TaxError::NameTooLong);
        }

        if rate < 0 {
            return Err(TaxError::NegativeRate);
        }

        self.code = code;
        self.name = name;
        self.rate = rate;
        self.is_active = is_active;
        self.updated_at = Timestamp::now();

        Ok(())
    }
}

/// Kesalahan aturan bisnis pajak.
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum TaxError {
    #[error("kode pajak wajib diisi")]
    EmptyCode,
    #[error("kode pajak maksimal {MAX_CODE_LEN} karakter")]
    CodeTooLong,
    #[error("nama pajak wajib diisi")]
    EmptyName,
    #[error("nama pajak maksimal {MAX_NAME_LEN} karakter")]
    NameTooLong,
    #[error("tarif pajak tidak boleh negatif")]
    NegativeRate,
}

#[cfg(test)]
mod tests {
    use super::*;
    use bigdecimal::BigDecimal;
    use std::str::FromStr;

    #[test]
    fn tax_baru_merapikan_spasi() {
        let tax = Tax::new(
            "  PPN  ",
            "  Pajak Pertambahan Nilai  ",
            BigDecimal::from_str("11.00").expect("desimal valid"),
        )
        .expect("data valid");

        assert_eq!(tax.code, "PPN");
        assert_eq!(tax.name, "Pajak Pertambahan Nilai");
        assert!(tax.is_active);
    }

    #[test]
    fn tax_menolak_kode_kosong() {
        let err =
            Tax::new("   ", "PPN", BigDecimal::from(0)).expect_err("kode kosong harus ditolak");

        assert_eq!(err, TaxError::EmptyCode);
    }

    #[test]
    fn tax_menolak_tarif_negatif() {
        let err =
            Tax::new("PPN", "PPN", BigDecimal::from(-1)).expect_err("tarif negatif harus ditolak");

        assert_eq!(err, TaxError::NegativeRate);
    }
}
