//! Hash dan verifikasi password dengan bcrypt.

use crate::error::AppError;

/// Batas keras bcrypt: byte ke-73 dan seterusnya diabaikan.
const MAX_PASSWORD_BYTES: usize = 72;

/// Meng-hash password dengan cost default bcrypt.
///
/// Password lebih dari 72 byte ditolak lebih dulu supaya pengguna tidak merasa
/// aman dengan password panjang yang sebenarnya terpotong diam-diam.
pub fn hash_password(plain: &str) -> Result<String, AppError> {
    check_length(plain)?;

    bcrypt::hash(plain, bcrypt::DEFAULT_COST).map_err(|e| AppError::Internal(anyhow::Error::new(e)))
}

/// Mencocokkan password dengan hash tersimpan.
pub fn verify_password(plain: &str, hash: &str) -> Result<bool, AppError> {
    check_length(plain)?;

    bcrypt::verify(plain, hash).map_err(|e| AppError::Internal(anyhow::Error::new(e)))
}

fn check_length(plain: &str) -> Result<(), AppError> {
    if plain.len() > MAX_PASSWORD_BYTES {
        return Err(AppError::validation(format!(
            "password maksimal {MAX_PASSWORD_BYTES} byte"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_dan_verify_password_benar() {
        let hash = hash_password("rahasia123").expect("hashing harus sukses");

        assert_ne!(hash, "rahasia123");
        assert!(verify_password("rahasia123", &hash).expect("verifikasi harus sukses"));
        assert!(!verify_password("rahasia456", &hash).expect("verifikasi harus sukses"));
    }

    #[test]
    fn password_lebih_dari_72_byte_ditolak() {
        let panjang = "a".repeat(MAX_PASSWORD_BYTES + 1);

        let err = hash_password(&panjang).expect_err("password kepanjangan harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
    }
}
