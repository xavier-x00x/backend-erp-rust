//! Entity `PosSession` dan aturan bisnisnya.
//!
//! Satu register hanya boleh punya satu sesi `open`. Saat ditutup, sesi
//! menyimpan kas aktual (`end_cash`) dan selisih terhadap `expected_cash`.
//! Kas aktual tidak pernah dipercaya dari klien untuk perhitungan lain.

use bigdecimal::{BigDecimal, Signed};
use jiff::Timestamp;
use uuid::Uuid;

/// Status sesi kasir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PosSessionStatus {
    Open,
    Closed,
}

impl PosSessionStatus {
    /// Nilai yang disimpan di kolom `status`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Closed => "closed",
        }
    }

    /// Membaca status dari database.
    pub fn parse(value: &str) -> Result<Self, PosSessionError> {
        match value.trim().to_lowercase().as_str() {
            "open" => Ok(Self::Open),
            "closed" => Ok(Self::Closed),
            _ => Err(PosSessionError::InvalidStatus),
        }
    }
}

/// Sesi kasir pada satu register.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PosSession {
    pub id: Uuid,
    pub pos_register_id: Uuid,
    pub warehouse_id: Uuid,
    pub store_id: Option<Uuid>,
    pub user_id: Uuid,
    pub start_time: Timestamp,
    pub end_time: Option<Timestamp>,
    pub start_cash: BigDecimal,
    /// Kas yang seharusnya ada di laci: kas awal ditambah penjualan tunai.
    pub expected_cash: BigDecimal,
    pub end_cash: Option<BigDecimal>,
    pub cash_difference: Option<BigDecimal>,
    pub status: PosSessionStatus,
    pub z_report_generated: bool,
    pub created_at: Timestamp,
}

impl PosSession {
    /// Membuka sesi baru dengan kas awal.
    ///
    /// `expected_cash` dimulai sama dengan kas awal; alur invoice POS menambah
    /// penjualan tunai ke nilai ini sebelum sesi ditutup.
    pub fn open(
        pos_register_id: Uuid,
        warehouse_id: Uuid,
        user_id: Uuid,
        start_cash: BigDecimal,
    ) -> Result<Self, PosSessionError> {
        ensure_non_negative(&start_cash, PosSessionError::NegativeStartCash)?;

        let now = Timestamp::now();
        Ok(Self {
            id: Uuid::now_v7(),
            pos_register_id,
            warehouse_id,
            store_id: None,
            user_id,
            start_time: now,
            end_time: None,
            expected_cash: start_cash.clone(),
            start_cash,
            end_cash: None,
            cash_difference: None,
            status: PosSessionStatus::Open,
            z_report_generated: false,
            created_at: now,
        })
    }

    /// Menutup sesi dengan kas aktual hasil hitung laci.
    ///
    /// Selisih dihitung di server: kas aktual dikurangi `expected_cash`.
    /// Selisih boleh negatif (kas kurang) dan tidak mengubah kas awal.
    pub fn close(&mut self, actual_cash: BigDecimal) -> Result<(), PosSessionError> {
        if self.status != PosSessionStatus::Open {
            return Err(PosSessionError::SessionNotOpen);
        }
        ensure_non_negative(&actual_cash, PosSessionError::NegativeActualCash)?;

        self.cash_difference = Some(&actual_cash - &self.expected_cash);
        self.end_cash = Some(actual_cash);
        self.end_time = Some(Timestamp::now());
        self.status = PosSessionStatus::Closed;

        Ok(())
    }
}

fn ensure_non_negative(value: &BigDecimal, error: PosSessionError) -> Result<(), PosSessionError> {
    if value.is_negative() {
        return Err(error);
    }

    Ok(())
}

/// Kesalahan aturan bisnis sesi kasir.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PosSessionError {
    #[error("kas awal tidak boleh negatif")]
    NegativeStartCash,
    #[error("kas aktual tidak boleh negatif")]
    NegativeActualCash,
    #[error("sesi sudah ditutup")]
    SessionNotOpen,
    #[error("status sesi tidak dikenal")]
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
    fn sesi_baru_terbuka_dengan_kas_awal() {
        let session = PosSession::open(
            Uuid::now_v7(),
            Uuid::nil(),
            Uuid::now_v7(),
            money("100000.00"),
        )
        .expect("valid");

        assert_eq!(session.status, PosSessionStatus::Open);
        assert_eq!(session.start_cash, money("100000.00"));
        assert_eq!(session.expected_cash, money("100000.00"));
        assert_eq!(session.end_time, None);
        assert_eq!(session.end_cash, None);
        assert!(!session.z_report_generated);
    }

    #[test]
    fn sesi_menolak_kas_awal_negatif() {
        let err = PosSession::open(Uuid::now_v7(), Uuid::nil(), Uuid::now_v7(), money("-1"))
            .expect_err("kas negatif harus ditolak");

        assert_eq!(err, PosSessionError::NegativeStartCash);
    }

    #[test]
    fn sesi_ditutup_menghitung_selisih_di_server() {
        let mut session = PosSession::open(
            Uuid::now_v7(),
            Uuid::nil(),
            Uuid::now_v7(),
            money("100000.00"),
        )
        .expect("valid");

        session
            .close(money("105000.50"))
            .expect("tutup sesi sukses");

        assert_eq!(session.status, PosSessionStatus::Closed);
        assert_eq!(session.end_cash, Some(money("105000.50")));
        assert_eq!(session.cash_difference, Some(money("5000.50")));
        assert!(session.end_time.is_some());
    }

    #[test]
    fn sesi_menolak_tutup_dua_kali() {
        let mut session =
            PosSession::open(Uuid::now_v7(), Uuid::nil(), Uuid::now_v7(), money("0.00"))
                .expect("valid");
        session.close(money("0.00")).expect("tutup pertama sukses");

        let err = session
            .close(money("0.00"))
            .expect_err("tutup kedua harus ditolak");

        assert_eq!(err, PosSessionError::SessionNotOpen);
    }

    #[test]
    fn sesi_menolak_kas_aktual_negatif() {
        let mut session =
            PosSession::open(Uuid::now_v7(), Uuid::nil(), Uuid::now_v7(), money("0.00"))
                .expect("valid");

        let err = session
            .close(money("-1"))
            .expect_err("kas aktual negatif harus ditolak");

        assert_eq!(err, PosSessionError::NegativeActualCash);
        assert_eq!(session.status, PosSessionStatus::Open);
    }

    #[test]
    fn status_hanya_menerima_nilai_yang_dikenal() {
        assert_eq!(
            PosSessionStatus::parse(" OPEN ").expect("valid"),
            PosSessionStatus::Open
        );
        assert_eq!(
            PosSessionStatus::parse("closed").expect("valid"),
            PosSessionStatus::Closed
        );
        assert_eq!(
            PosSessionStatus::parse("batal"),
            Err(PosSessionError::InvalidStatus)
        );
    }
}
