//! Entity `Brand` dan aturan bisnisnya.
//!
//! Entity tidak tahu soal HTTP maupun SQL. Kesalahan aturan bisnis diwakili
//! [`BrandError`] dan baru diterjemahkan menjadi `AppError` di lapisan cqrs.

use jiff::Timestamp;
use uuid::Uuid;

/// Panjang maksimum nama brand, sama dengan kolom `brands.name VARCHAR(255)`.
pub const MAX_NAME_LEN: usize = 255;

/// Merek produk. `is_active = false` berarti brand dinonaktifkan, bukan dihapus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Brand {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Brand {
    /// Membuat brand baru yang langsung aktif.
    ///
    /// ID dibuat di sini memakai UUID v7 agar urut berdasarkan waktu dan tidak
    /// bergantung pada `LAST_INSERT_ID` MySQL.
    pub fn new(name: impl Into<String>, description: Option<String>) -> Result<Self, BrandError> {
        let name = name.into().trim().to_string();

        if name.is_empty() {
            return Err(BrandError::EmptyName);
        }
        if name.chars().count() > MAX_NAME_LEN {
            return Err(BrandError::NameTooLong);
        }

        // Deskripsi kosong/spasi diperlakukan sama dengan tidak diisi.
        let description = description
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        let now = Timestamp::now();

        Ok(Self {
            id: Uuid::now_v7(),
            name,
            description,
            is_active: true,
            created_at: now,
            updated_at: now,
        })
    }

    /// Menonaktifkan brand tanpa menghapus barisnya.
    ///
    /// Baris dipertahankan karena produk lama masih merujuk `brand_id`.
    pub fn deactivate(&mut self) {
        self.is_active = false;
        self.updated_at = Timestamp::now();
    }

    /// Memperbarui data brand. Mengembalikan kesalahan validasi nama.
    pub fn update(
        &mut self,
        name: impl Into<String>,
        description: Option<String>,
        is_active: bool,
    ) -> Result<(), BrandError> {
        let name = name.into().trim().to_string();

        if name.is_empty() {
            return Err(BrandError::EmptyName);
        }
        if name.chars().count() > MAX_NAME_LEN {
            return Err(BrandError::NameTooLong);
        }

        let description = description
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        self.name = name;
        self.description = description;
        self.is_active = is_active;
        self.updated_at = Timestamp::now();

        Ok(())
    }
}

/// Kesalahan aturan bisnis brand.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum BrandError {
    #[error("nama brand wajib diisi")]
    EmptyName,
    #[error("nama brand maksimal {MAX_NAME_LEN} karakter")]
    NameTooLong,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brand_baru_merapikan_spasi_dan_langsung_aktif() {
        let brand = Brand::new("  Kopi Nusantara  ", Some("   ".into())).expect("nama valid");

        assert_eq!(brand.name, "Kopi Nusantara");
        assert_eq!(brand.description, None);
        assert!(brand.is_active);
    }

    #[test]
    fn brand_menolak_nama_kosong() {
        let err = Brand::new("   ", None).expect_err("nama kosong harus ditolak");

        assert_eq!(err, BrandError::EmptyName);
    }

    #[test]
    fn brand_menonaktifkan_dirinya() {
        let mut brand = Brand::new("Kopi", None).expect("nama valid");

        brand.deactivate();

        assert!(!brand.is_active);
    }
}
