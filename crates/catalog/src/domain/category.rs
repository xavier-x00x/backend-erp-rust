//! Entity `Category` dan aturan bisnisnya.
//!
//! Kategori memakai pola adjacency list: `parent_id` menunjuk ke kategori
//! induk. Pemeriksaan siklus dan keberadaan induk dilakukan di lapisan cqrs
//! karena butuh akses repository.

use jiff::Timestamp;
use uuid::Uuid;

/// Panjang maksimum nama kategori, sama dengan kolom `categories.name VARCHAR(255)`.
pub const MAX_NAME_LEN: usize = 255;

/// Kategori produk. `is_active = false` berarti dinonaktifkan, bukan dihapus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Category {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub parent_id: Option<Uuid>,
    pub is_active: bool,
    pub sort_order: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Category {
    /// Membuat kategori baru yang langsung aktif.
    ///
    /// ID dibuat di sini memakai UUID v7 agar urut berdasarkan waktu dan tidak
    /// bergantung pada `LAST_INSERT_ID` MySQL.
    pub fn new(
        name: impl Into<String>,
        description: Option<String>,
        parent_id: Option<Uuid>,
        sort_order: i32,
    ) -> Result<Self, CategoryError> {
        let name = name.into().trim().to_string();

        if name.is_empty() {
            return Err(CategoryError::EmptyName);
        }
        if name.chars().count() > MAX_NAME_LEN {
            return Err(CategoryError::NameTooLong);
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
            parent_id,
            is_active: true,
            sort_order,
            created_at: now,
            updated_at: now,
        })
    }

    /// Menonaktifkan kategori tanpa menghapus barisnya.
    ///
    /// Baris dipertahankan karena produk lama masih merujuk `category_id`.
    pub fn deactivate(&mut self) {
        self.is_active = false;
        self.updated_at = Timestamp::now();
    }

    /// Memperbarui data kategori. Mengembalikan kesalahan validasi nama.
    pub fn update(
        &mut self,
        name: impl Into<String>,
        description: Option<String>,
        parent_id: Option<Uuid>,
        sort_order: i32,
        is_active: bool,
    ) -> Result<(), CategoryError> {
        let name = name.into().trim().to_string();

        if name.is_empty() {
            return Err(CategoryError::EmptyName);
        }
        if name.chars().count() > MAX_NAME_LEN {
            return Err(CategoryError::NameTooLong);
        }

        let description = description
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        if parent_id == Some(self.id) {
            return Err(CategoryError::SelfParent);
        }

        self.name = name;
        self.description = description;
        self.parent_id = parent_id;
        self.sort_order = sort_order;
        self.is_active = is_active;
        self.updated_at = Timestamp::now();

        Ok(())
    }
}

/// Kesalahan aturan bisnis kategori.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum CategoryError {
    #[error("nama kategori wajib diisi")]
    EmptyName,
    #[error("nama kategori maksimal {MAX_NAME_LEN} karakter")]
    NameTooLong,
    #[error("kategori tidak boleh menjadi induk dirinya sendiri")]
    SelfParent,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kategori_baru_merapikan_spasi_dan_langsung_aktif() {
        let kategori =
            Category::new("  Elektronik  ", Some("   ".into()), None, 10).expect("nama valid");

        assert_eq!(kategori.name, "Elektronik");
        assert_eq!(kategori.description, None);
        assert!(kategori.is_active);
        assert_eq!(kategori.sort_order, 10);
    }

    #[test]
    fn kategori_menolak_nama_kosong() {
        let err = Category::new("   ", None, None, 0).expect_err("nama kosong harus ditolak");

        assert_eq!(err, CategoryError::EmptyName);
    }

    #[test]
    fn kategori_menonaktifkan_dirinya() {
        let mut kategori = Category::new("Makanan", None, None, 0).expect("nama valid");

        kategori.deactivate();

        assert!(!kategori.is_active);
    }
}
