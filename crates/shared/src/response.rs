//! Amplop response seragam (lihat `rules.md` bagian 19).
//!
//! Semua endpoint sukses maupun gagal mengembalikan bentuk yang sama agar
//! klien punya satu jalur parsing.

use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub errors: Vec<ApiError>,
    pub meta: Option<Meta>,
}

#[derive(Debug, Serialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct Meta {
    pub page: u32,
    pub limit: u32,
    pub total: u64,
    pub total_pages: u32,
}

impl Meta {
    /// Menghitung `total_pages` dari total baris dan limit halaman.
    ///
    /// `limit` 0 dinaikkan menjadi 1 supaya tidak terjadi pembagian nol.
    pub fn new(page: u32, limit: u32, total: u64) -> Self {
        let limit = limit.max(1);
        let total_pages = total.div_ceil(u64::from(limit)) as u32;

        Self {
            page,
            limit,
            total,
            total_pages,
        }
    }
}

impl<T: Serialize> ApiResponse<T> {
    /// Response sukses tanpa paginasi.
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            errors: Vec::new(),
            meta: None,
        }
    }

    /// Response sukses untuk daftar yang berhalaman.
    pub fn with_meta(data: T, meta: Meta) -> Self {
        Self {
            success: true,
            data: Some(data),
            errors: Vec::new(),
            meta: Some(meta),
        }
    }

    /// Response gagal. Dipakai `AppError::into_response`.
    pub fn error(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            success: false,
            data: None,
            errors: vec![ApiError {
                code: code.into(),
                message: message.into(),
            }],
            meta: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meta_menghitung_total_pages_dengan_pembulatan_ke_atas() {
        let meta = Meta::new(1, 20, 153);

        assert_eq!(meta.total_pages, 8);
    }

    #[test]
    fn meta_tidak_panik_saat_limit_nol() {
        let meta = Meta::new(1, 0, 3);

        assert_eq!(meta.limit, 1);
        assert_eq!(meta.total_pages, 3);
    }
}
