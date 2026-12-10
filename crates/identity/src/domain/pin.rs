//! Aturan PIN persetujuan.
//!
//! PIN dipakai untuk menyetujui tindakan istimewa, misalnya penerimaan barang
//! melebihi jumlah pesanan. PIN disimpan sebagai hash bcrypt, jadi aturan di
//! sini hanya memeriksa bentuknya sebelum di-hash. Karena hanya 6 angka, PIN
//! salah dibatasi [`PIN_MAX_ATTEMPTS`] kali sebelum dikunci [`PIN_LOCK_SECONDS`]
//! detik.

/// Panjang PIN dalam angka.
pub const PIN_LEN: usize = 6;

/// Percobaan PIN salah sebelum PIN dikunci sementara.
pub const PIN_MAX_ATTEMPTS: u32 = 5;

/// Lama kunci PIN setelah batas percobaan terlampaui.
pub const PIN_LOCK_SECONDS: i64 = 15 * 60;

/// PIN harus tepat [`PIN_LEN`] angka, tanpa spasi di dalam.
pub fn ensure_pin(raw: &str) -> Result<(), PinError> {
    let pin = raw.trim();

    if pin.chars().count() != PIN_LEN || !pin.chars().all(|value| value.is_ascii_digit()) {
        return Err(PinError::PinTidakValid);
    }

    Ok(())
}

/// Kesalahan aturan PIN.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PinError {
    #[error("PIN harus {PIN_LEN} angka")]
    PinTidakValid,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pin_enam_angka_diterima() {
        assert!(ensure_pin("123456").is_ok());
        assert!(ensure_pin(" 123456 ").is_ok());
    }

    #[test]
    fn pin_salah_bentuk_ditolak() {
        assert_eq!(ensure_pin("12345"), Err(PinError::PinTidakValid));
        assert_eq!(ensure_pin("1234567"), Err(PinError::PinTidakValid));
        assert_eq!(ensure_pin("12345a"), Err(PinError::PinTidakValid));
        assert_eq!(ensure_pin(""), Err(PinError::PinTidakValid));
        assert_eq!(ensure_pin("12 456"), Err(PinError::PinTidakValid));
    }
}
