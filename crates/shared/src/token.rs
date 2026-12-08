//! Hash token sesi.
//!
//! `user_sessions` hanya menyimpan `token_hash`, bukan token asli (aturan khusus
//! Fase 5 nomor 4). Hash harus deterministik agar sesi bisa dicari saat logout,
//! jadi dipakai SHA-256, bukan bcrypt yang bersalt acak.

use sha2::{Digest, Sha256};

/// Mengubah token menjadi hash SHA-256 heksadesimal (64 karakter).
pub fn hash_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    let mut out = String::with_capacity(digest.len() * 2);

    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_stabil_dan_berbeda_antar_token() {
        let hash = hash_token("token-a");

        assert_eq!(hash, hash_token("token-a"));
        assert_ne!(hash, hash_token("token-b"));
        assert_eq!(hash.len(), 64);
        assert_ne!(hash, "token-a");
    }
}
