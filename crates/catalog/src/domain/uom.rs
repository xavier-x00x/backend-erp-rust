//! Entity `Uom` (satuan ukur) dan aturan bisnisnya.

use jiff::Timestamp;
use uuid::Uuid;

/// Panjang maksimum kode satuan, sama dengan kolom `uoms.code VARCHAR(50)`.
pub const MAX_CODE_LEN: usize = 50;

/// Panjang maksimum nama satuan, sama dengan kolom `uoms.name VARCHAR(100)`.
pub const MAX_NAME_LEN: usize = 100;

/// Panjang maksimum singkatan, sama dengan kolom `uoms.abbreviation VARCHAR(20)`.
pub const MAX_ABBREVIATION_LEN: usize = 20;

/// Satuan ukur. `is_active = false` berarti dinonaktifkan, bukan dihapus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uom {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub abbreviation: Option<String>,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Uom {
    /// Membuat satuan baru yang langsung aktif.
    pub fn new(
        code: impl Into<String>,
        name: impl Into<String>,
        abbreviation: Option<String>,
    ) -> Result<Self, UomError> {
        let code = code.into().trim().to_string();
        if code.is_empty() {
            return Err(UomError::EmptyCode);
        }
        if code.chars().count() > MAX_CODE_LEN {
            return Err(UomError::CodeTooLong);
        }

        let name = name.into().trim().to_string();
        if name.is_empty() {
            return Err(UomError::EmptyName);
        }
        if name.chars().count() > MAX_NAME_LEN {
            return Err(UomError::NameTooLong);
        }

        let abbreviation = abbreviation
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());
        if let Some(value) = &abbreviation
            && value.chars().count() > MAX_ABBREVIATION_LEN
        {
            return Err(UomError::AbbreviationTooLong);
        }

        let now = Timestamp::now();

        Ok(Self {
            id: Uuid::now_v7(),
            code,
            name,
            abbreviation,
            is_active: true,
            created_at: now,
            updated_at: now,
        })
    }

    /// Menonaktifkan satuan tanpa menghapus barisnya.
    pub fn deactivate(&mut self) {
        self.is_active = false;
        self.updated_at = Timestamp::now();
    }

    /// Memperbarui data satuan.
    pub fn update(
        &mut self,
        code: impl Into<String>,
        name: impl Into<String>,
        abbreviation: Option<String>,
        is_active: bool,
    ) -> Result<(), UomError> {
        let code = code.into().trim().to_string();
        if code.is_empty() {
            return Err(UomError::EmptyCode);
        }
        if code.chars().count() > MAX_CODE_LEN {
            return Err(UomError::CodeTooLong);
        }

        let name = name.into().trim().to_string();
        if name.is_empty() {
            return Err(UomError::EmptyName);
        }
        if name.chars().count() > MAX_NAME_LEN {
            return Err(UomError::NameTooLong);
        }

        let abbreviation = abbreviation
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());
        if let Some(value) = &abbreviation
            && value.chars().count() > MAX_ABBREVIATION_LEN
        {
            return Err(UomError::AbbreviationTooLong);
        }

        self.code = code;
        self.name = name;
        self.abbreviation = abbreviation;
        self.is_active = is_active;
        self.updated_at = Timestamp::now();

        Ok(())
    }
}

/// Kesalahan aturan bisnis satuan.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum UomError {
    #[error("kode satuan wajib diisi")]
    EmptyCode,
    #[error("kode satuan maksimal {MAX_CODE_LEN} karakter")]
    CodeTooLong,
    #[error("nama satuan wajib diisi")]
    EmptyName,
    #[error("nama satuan maksimal {MAX_NAME_LEN} karakter")]
    NameTooLong,
    #[error("singkatan satuan maksimal {MAX_ABBREVIATION_LEN} karakter")]
    AbbreviationTooLong,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uom_baru_merapikan_spasi() {
        let uom = Uom::new("  PCS  ", "  Pieces  ", Some("   ".into())).expect("data valid");

        assert_eq!(uom.code, "PCS");
        assert_eq!(uom.name, "Pieces");
        assert_eq!(uom.abbreviation, None);
        assert!(uom.is_active);
    }

    #[test]
    fn uom_menolak_kode_kosong() {
        let err = Uom::new("   ", "Pieces", None).expect_err("kode kosong harus ditolak");

        assert_eq!(err, UomError::EmptyCode);
    }

    #[test]
    fn uom_menolak_nama_kosong() {
        let err = Uom::new("PCS", "   ", None).expect_err("nama kosong harus ditolak");

        assert_eq!(err, UomError::EmptyName);
    }
}
