//! Entity `PosRegister` dan aturan bisnisnya.
//!
//! Tabel `pos_registers` tidak punya kolom `is_active`; status aktif memakai
//! kolom `status` (`active`/`inactive`). Menonaktifkan register berarti
//! mengubah status, bukan menghapus baris, karena sesi POS lama merujuknya.

use bigdecimal::{BigDecimal, Signed};
use jiff::Timestamp;
use uuid::Uuid;

/// Panjang maksimum nama register, sama dengan kolom `pos_registers.name`.
pub const MAX_NAME_LEN: usize = 255;
/// Panjang maksimum kode register, sama dengan kolom `pos_registers.code`.
pub const MAX_CODE_LEN: usize = 100;

/// Status register kasir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PosRegisterStatus {
    Active,
    Inactive,
}

impl PosRegisterStatus {
    /// Nilai yang disimpan di kolom `status`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Inactive => "inactive",
        }
    }

    /// Membaca status dari database atau request.
    pub fn parse(value: &str) -> Result<Self, PosRegisterError> {
        match value.trim().to_lowercase().as_str() {
            "active" => Ok(Self::Active),
            "inactive" => Ok(Self::Inactive),
            _ => Err(PosRegisterError::InvalidStatus),
        }
    }
}

/// Mesin kasir tempat sesi POS dibuka.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PosRegister {
    pub id: Uuid,
    pub name: String,
    pub code: String,
    pub status: PosRegisterStatus,
    pub starting_cash: BigDecimal,
    pub warehouse_id: Uuid,
    pub store_id: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl PosRegister {
    /// Membuat register baru yang langsung aktif.
    ///
    /// ID dibuat di sini memakai UUID v7 agar urut berdasarkan waktu dan tidak
    /// bergantung pada `LAST_INSERT_ID` MySQL.
    pub fn new(
        name: impl Into<String>,
        code: impl Into<String>,
        starting_cash: BigDecimal,
        warehouse_id: Uuid,
    ) -> Result<Self, PosRegisterError> {
        let name = normalize(
            name.into(),
            MAX_NAME_LEN,
            PosRegisterError::EmptyName,
            PosRegisterError::NameTooLong,
        )?;
        let code = normalize(
            code.into(),
            MAX_CODE_LEN,
            PosRegisterError::EmptyCode,
            PosRegisterError::CodeTooLong,
        )?;
        ensure_non_negative(&starting_cash)?;

        let now = Timestamp::now();
        Ok(Self {
            id: Uuid::now_v7(),
            name,
            code,
            status: PosRegisterStatus::Active,
            starting_cash,
            warehouse_id,
            store_id: None,
            created_at: now,
            updated_at: now,
        })
    }

    /// Memperbarui register. `status` ikut diubah agar bisa diaktifkan lagi.
    pub fn update(
        &mut self,
        name: impl Into<String>,
        code: impl Into<String>,
        starting_cash: BigDecimal,
        status: PosRegisterStatus,
    ) -> Result<(), PosRegisterError> {
        let name = normalize(
            name.into(),
            MAX_NAME_LEN,
            PosRegisterError::EmptyName,
            PosRegisterError::NameTooLong,
        )?;
        let code = normalize(
            code.into(),
            MAX_CODE_LEN,
            PosRegisterError::EmptyCode,
            PosRegisterError::CodeTooLong,
        )?;
        ensure_non_negative(&starting_cash)?;

        self.name = name;
        self.code = code;
        self.starting_cash = starting_cash;
        self.status = status;
        self.updated_at = Timestamp::now();

        Ok(())
    }

    /// Menonaktifkan register tanpa menghapus barisnya.
    pub fn deactivate(&mut self) {
        self.status = PosRegisterStatus::Inactive;
        self.updated_at = Timestamp::now();
    }
}

fn normalize(
    value: String,
    max: usize,
    empty: PosRegisterError,
    too_long: PosRegisterError,
) -> Result<String, PosRegisterError> {
    let value = value.trim().to_string();
    if value.is_empty() {
        return Err(empty);
    }
    if value.chars().count() > max {
        return Err(too_long);
    }

    Ok(value)
}

fn ensure_non_negative(value: &BigDecimal) -> Result<(), PosRegisterError> {
    if value.is_negative() {
        return Err(PosRegisterError::NegativeStartingCash);
    }

    Ok(())
}

/// Kesalahan aturan bisnis register kasir.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PosRegisterError {
    #[error("nama register wajib diisi")]
    EmptyName,
    #[error("nama register maksimal {MAX_NAME_LEN} karakter")]
    NameTooLong,
    #[error("kode register wajib diisi")]
    EmptyCode,
    #[error("kode register maksimal {MAX_CODE_LEN} karakter")]
    CodeTooLong,
    #[error("kas awal tidak boleh negatif")]
    NegativeStartingCash,
    #[error("status register harus active atau inactive")]
    InvalidStatus,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn money(value: &str) -> BigDecimal {
        BigDecimal::from_str(value).expect("desimal valid")
    }

    #[test]
    fn register_baru_merapikan_spasi_dan_langsung_aktif() {
        let register = PosRegister::new(
            "  Kasir 1  ",
            "  POS-01  ",
            money("150000.50"),
            uuid::Uuid::nil(),
        )
        .expect("data valid");

        assert_eq!(register.name, "Kasir 1");
        assert_eq!(register.code, "POS-01");
        assert_eq!(register.status, PosRegisterStatus::Active);
        assert_eq!(register.starting_cash, money("150000.50"));
    }

    #[test]
    fn register_menolak_kas_awal_negatif() {
        let err = PosRegister::new("Kasir 1", "POS-01", money("-1"), uuid::Uuid::nil())
            .expect_err("kas negatif harus ditolak");

        assert_eq!(err, PosRegisterError::NegativeStartingCash);
    }

    #[test]
    fn register_menolak_nama_kosong() {
        let err = PosRegister::new("   ", "POS-01", BigDecimal::from(0), uuid::Uuid::nil())
            .expect_err("nama kosong harus ditolak");

        assert_eq!(err, PosRegisterError::EmptyName);
    }

    #[test]
    fn register_menonaktifkan_dirinya() {
        let mut register =
            PosRegister::new("Kasir 1", "POS-01", BigDecimal::from(0), uuid::Uuid::nil())
                .expect("data valid");

        register.deactivate();

        assert_eq!(register.status, PosRegisterStatus::Inactive);
    }

    #[test]
    fn status_hanya_menerima_nilai_yang_dikenal() {
        assert_eq!(
            PosRegisterStatus::parse(" ACTIVE ").expect("valid"),
            PosRegisterStatus::Active
        );
        assert_eq!(
            PosRegisterStatus::parse("inactive"),
            Ok(PosRegisterStatus::Inactive)
        );
        assert_eq!(
            PosRegisterStatus::parse("tutup"),
            Err(PosRegisterError::InvalidStatus)
        );
    }
}
