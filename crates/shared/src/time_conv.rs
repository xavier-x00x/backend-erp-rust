//! Konversi waktu: `time` di database, `jiff` di domain (lihat `rules.md` 7.4).
//!
//! `jiff-sqlx` belum mendukung MySQL, jadi setiap mapper memakai dua helper di
//! bawah ini. Zona waktu selalu UTC; konversi ke zona lokal hanya boleh terjadi
//! di presentation.

use jiff::Timestamp;
use time::PrimitiveDateTime;

use crate::error::AppError;

/// `DATETIME(6)` dari MySQL menjadi [`Timestamp`] UTC.
pub fn sql_to_ts(dt: PrimitiveDateTime) -> Result<Timestamp, AppError> {
    Timestamp::from_second(dt.assume_utc().unix_timestamp())
        .map_err(|err| AppError::Internal(anyhow::Error::new(err)))
}

/// [`Timestamp`] UTC menjadi `DATETIME(6)` untuk di-bind ke MySQL.
///
/// Kolom `DATETIME` MySQL berhenti di tahun 9999, jauh di dalam rentang [`time`],
/// sehingga `expect` di sini tidak dapat gagal untuk nilai yang berasal dari
/// database maupun `Timestamp::now()`.
pub fn ts_to_sql(ts: Timestamp) -> PrimitiveDateTime {
    let odt = time::OffsetDateTime::from_unix_timestamp(ts.as_second())
        .expect("Timestamp domain selalu berada dalam rentang DATETIME MySQL");

    PrimitiveDateTime::new(odt.date(), odt.time())
}

/// `DATE` dari MySQL menjadi [`jiff::civil::Date`] (tanggal tanpa zona waktu).
pub fn sql_to_date(d: time::Date) -> Result<jiff::civil::Date, AppError> {
    jiff::civil::Date::new(d.year() as i16, d.month() as i8, d.day() as i8)
        .map_err(|err| AppError::Internal(anyhow::Error::new(err)))
}

/// [`jiff::civil::Date`] menjadi `DATE` MySQL.
///
/// Nilai [`jiff::civil::Date`] selalu tanggal yang valid, sehingga `expect`
/// di sini tidak dapat gagal.
pub fn date_to_sql(d: jiff::civil::Date) -> time::Date {
    time::Date::from_calendar_date(
        d.year() as i32,
        time::Month::try_from(d.month() as u8).expect("bulan domain selalu valid"),
        d.day() as u8,
    )
    .expect("tanggal domain selalu valid")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn konversi_bolak_balik_mempertahankan_detik() {
        let ts = Timestamp::from_second(1_767_225_600).expect("detik valid");

        let kembali = sql_to_ts(ts_to_sql(ts)).expect("konversi balik harus berhasil");

        assert_eq!(kembali, ts);
    }

    #[test]
    fn konversi_tanggal_bolak_balik_mempertahankan_nilai() {
        let d = jiff::civil::Date::new(2026, 1, 15).expect("tanggal valid");

        let kembali = sql_to_date(date_to_sql(d)).expect("konversi balik harus berhasil");

        assert_eq!(kembali, d);
    }
}
