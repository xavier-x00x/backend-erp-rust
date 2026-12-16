//! Penerbitan dan verifikasi JWT (HS256).
//!
//! `exp` dan `iat` disimpan dalam **detik** karena itu satuan yang dibaca
//! pustaka JWT standar. Memakai milidetik membuat token dianggap kedaluwarsa
//! jauh lebih cepat dari yang dimaksud.

use jiff::Timestamp;
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::AppError;

/// Isi token. `sub` berisi id user, `role` dipakai middleware permission.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub role: String,
    pub exp: i64,
    pub iat: i64,
    /// ID unik token. Tanpa ini, dua token untuk user yang sama yang terbit
    /// pada detik yang sama akan identik, sehingga rotasi sesi bentrok dengan
    /// `uq_user_sessions_token_hash`.
    pub jti: String,
    /// ID cabang (store) pemilik user; `None` berarti global/tidak terikat.
    #[serde(default)]
    pub store_id: Option<String>,
}

/// Menerbitkan token akses untuk satu user.
pub fn issue(
    user_id: Uuid,
    role: &str,
    secret: &str,
    ttl_seconds: i64,
) -> Result<String, AppError> {
    issue_with_store(user_id, role, None, secret, ttl_seconds)
}

/// Menerbitkan token akses untuk satu user beserta cabang (store) opsional.
pub fn issue_with_store(
    user_id: Uuid,
    role: &str,
    store_id: Option<Uuid>,
    secret: &str,
    ttl_seconds: i64,
) -> Result<String, AppError> {
    let now = Timestamp::now().as_second();
    let claims = Claims {
        sub: user_id.to_string(),
        role: role.to_string(),
        exp: now + ttl_seconds,
        iat: now,
        jti: Uuid::now_v7().to_string(),
        store_id: store_id.map(|value| value.to_string()),
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(anyhow::Error::new(e)))
}

/// Memverifikasi tanda tangan dan masa berlaku token.
///
/// Semua kegagalan disengaja menjadi satu pesan yang sama agar penyerang tidak
/// bisa membedakan token rusak, salah tanda tangan, dan kedaluwarsa.
pub fn verify(token: &str, secret: &str) -> Result<Claims, AppError> {
    let mut validation = Validation::default();
    validation.validate_exp = true;
    // Default jsonwebtoken memberi toleransi 60 detik; token yang sudah lewat
    // masa berlakunya harus langsung ditolak.
    validation.leeway = 0;

    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map(|data| data.claims)
    .map_err(|_| AppError::Unauthorized("token tidak valid atau kedaluwarsa".into()))
}

/// Memverifikasi tanda tangan token **tanpa** memeriksa `exp`.
///
/// Dipakai `POST /identity/refresh`: token akses yang sudah lewat masa berlaku
/// masih boleh ditukar selama baris `user_sessions` miliknya belum dicabut dan
/// belum lewat `expires_at`. Dengan begitu sesi di database yang menjadi sumber
/// kebenaran, bukan `exp` pada token.
pub fn verify_allow_expired(token: &str, secret: &str) -> Result<Claims, AppError> {
    let mut validation = Validation::default();
    validation.validate_exp = false;
    validation.leeway = 0;

    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map(|data| data.claims)
    .map_err(|_| AppError::Unauthorized("token tidak valid".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "rahasia-uji-minimal-32-karakter-ya";

    #[test]
    fn token_valid_diterima() {
        let user_id = Uuid::now_v7();
        let token = issue(user_id, "admin", SECRET, 60).expect("penerbitan token harus sukses");

        let claims = verify(&token, SECRET).expect("token yang baru terbit harus valid");

        assert_eq!(claims.sub, user_id.to_string());
        assert_eq!(claims.role, "admin");
        assert!(claims.exp > claims.iat);
    }

    #[test]
    fn token_kedaluwarsa_ditolak() {
        let token = issue(Uuid::now_v7(), "admin", SECRET, -60).expect("penerbitan token sukses");

        let err = verify(&token, SECRET).expect_err("token kedaluwarsa harus ditolak");

        assert!(matches!(err, AppError::Unauthorized(_)));
    }

    #[test]
    fn token_kedaluwarsa_lolos_verifikasi_tanpa_exp() {
        let user_id = Uuid::now_v7();
        let token = issue(user_id, "admin", SECRET, -60).expect("penerbitan token sukses");

        let claims = verify_allow_expired(&token, SECRET)
            .expect("verifikasi tanpa exp harus menerima token kedaluwarsa");

        assert_eq!(claims.sub, user_id.to_string());
    }

    #[test]
    fn token_dengan_tanda_tangan_lain_tetap_ditolak_tanpa_exp() {
        let token =
            issue(Uuid::now_v7(), "admin", SECRET, 60).expect("penerbitan token harus sukses");

        let err = verify_allow_expired(&token, "secret-yang-berbeda-32-karakter-ok")
            .expect_err("tanda tangan berbeda harus ditolak");

        assert!(matches!(err, AppError::Unauthorized(_)));
    }

    #[test]
    fn token_berbeda_untuk_user_dan_detik_yang_sama() {
        let user_id = Uuid::now_v7();
        let pertama = issue(user_id, "admin", SECRET, 60).expect("penerbitan token sukses");
        let kedua = issue(user_id, "admin", SECRET, 60).expect("penerbitan token sukses");

        assert_ne!(pertama, kedua);
    }

    #[test]
    fn token_dengan_secret_lain_ditolak() {
        let token =
            issue(Uuid::now_v7(), "admin", SECRET, 60).expect("penerbitan token harus sukses");

        let err = verify(&token, "secret-yang-berbeda-32-karakter-ok")
            .expect_err("tanda tangan berbeda harus ditolak");

        assert!(matches!(err, AppError::Unauthorized(_)));
    }
}
