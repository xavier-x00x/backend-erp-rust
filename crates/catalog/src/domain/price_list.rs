//! Entity `PriceList` dan aturan bisnisnya.

use jiff::Timestamp;
use uuid::Uuid;

/// Panjang maksimum nama daftar harga.
pub const MAX_NAME_LEN: usize = 255;

/// Daftar harga. `is_active = false` berarti dinonaktifkan.
#[derive(Debug, Clone, PartialEq)]
pub struct PriceList {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub starts_at: Option<Timestamp>,
    pub ends_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl PriceList {
    /// Membuat daftar harga baru yang langsung aktif.
    pub fn new(
        name: impl Into<String>,
        description: Option<String>,
        starts_at: Option<Timestamp>,
        ends_at: Option<Timestamp>,
    ) -> Result<Self, PriceListError> {
        let name = name.into().trim().to_string();
        if name.is_empty() {
            return Err(PriceListError::EmptyName);
        }
        if name.chars().count() > MAX_NAME_LEN {
            return Err(PriceListError::NameTooLong);
        }

        if let (Some(starts), Some(ends)) = (starts_at, ends_at)
            && starts > ends
        {
            return Err(PriceListError::InvalidPeriod);
        }

        let description = description
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        let now = Timestamp::now();

        Ok(Self {
            id: Uuid::now_v7(),
            name,
            description,
            is_active: true,
            starts_at,
            ends_at,
            created_at: now,
            updated_at: now,
        })
    }

    /// Menonaktifkan daftar harga tanpa menghapus barisnya.
    pub fn deactivate(&mut self) {
        self.is_active = false;
        self.updated_at = Timestamp::now();
    }

    /// Memperbarui data daftar harga.
    pub fn update(
        &mut self,
        name: impl Into<String>,
        description: Option<String>,
        starts_at: Option<Timestamp>,
        ends_at: Option<Timestamp>,
        is_active: bool,
    ) -> Result<(), PriceListError> {
        let name = name.into().trim().to_string();
        if name.is_empty() {
            return Err(PriceListError::EmptyName);
        }
        if name.chars().count() > MAX_NAME_LEN {
            return Err(PriceListError::NameTooLong);
        }

        if let (Some(starts), Some(ends)) = (starts_at, ends_at)
            && starts > ends
        {
            return Err(PriceListError::InvalidPeriod);
        }

        let description = description
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        self.name = name;
        self.description = description;
        self.starts_at = starts_at;
        self.ends_at = ends_at;
        self.is_active = is_active;
        self.updated_at = Timestamp::now();

        Ok(())
    }
}

/// Kesalahan aturan bisnis daftar harga.
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum PriceListError {
    #[error("nama daftar harga wajib diisi")]
    EmptyName,
    #[error("nama daftar harga maksimal {MAX_NAME_LEN} karakter")]
    NameTooLong,
    #[error("periode daftar harga tidak valid")]
    InvalidPeriod,
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::Timestamp;
    use std::str::FromStr;

    #[test]
    fn price_list_baru_merapikan_spasi() {
        let price_list =
            PriceList::new("  Harga Grosir  ", Some("  deskripsi  ".into()), None, None)
                .expect("data valid");

        assert_eq!(price_list.name, "Harga Grosir");
        assert_eq!(price_list.description.as_deref(), Some("deskripsi"));
        assert!(price_list.is_active);
    }

    #[test]
    fn price_list_menolak_nama_kosong() {
        let err = PriceList::new("   ", None, None, None).expect_err("nama kosong harus ditolak");

        assert_eq!(err, PriceListError::EmptyName);
    }

    #[test]
    fn price_list_menolak_periode_terbalik() {
        let starts = Timestamp::from_str("2026-01-02T00:00:00Z").expect("timestamp valid");
        let ends = Timestamp::from_str("2026-01-01T00:00:00Z").expect("timestamp valid");

        let err = PriceList::new("Harga", None, Some(starts), Some(ends))
            .expect_err("periode terbalik harus ditolak");

        assert_eq!(err, PriceListError::InvalidPeriod);
    }
}
