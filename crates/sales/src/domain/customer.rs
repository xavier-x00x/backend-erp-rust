//! Entity `Customer` dan aturan bisnisnya.
//!
//! Customer dinonaktifkan (`is_active = false`), bukan dihapus, karena invoice
//! lama masih merujuk `customer_id`. Kesalahan aturan bisnis diwakili
//! [`CustomerError`] dan diterjemahkan menjadi `AppError` di lapisan cqrs.

use jiff::Timestamp;
use uuid::Uuid;

/// Panjang maksimum kode customer, sama dengan kolom `customers.code`.
pub const MAX_CODE_LEN: usize = 100;
/// Panjang maksimum nama customer, sama dengan kolom `customers.name`.
pub const MAX_NAME_LEN: usize = 255;
/// Panjang maksimum email, sama dengan kolom `customers.email`.
pub const MAX_EMAIL_LEN: usize = 255;
/// Panjang maksimum telepon, sama dengan kolom `customers.phone`.
pub const MAX_PHONE_LEN: usize = 50;
/// Panjang maksimum NPWP, sama dengan kolom `customers.tax_id`.
pub const MAX_TAX_ID_LEN: usize = 100;

/// Pelanggan yang bisa dipakai invoice POS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Customer {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub tax_id: Option<String>,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Customer {
    /// Membuat customer baru yang langsung aktif.
    ///
    /// ID dibuat di sini memakai UUID v7 agar urut berdasarkan waktu dan tidak
    /// bergantung pada `LAST_INSERT_ID` MySQL.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        code: impl Into<String>,
        name: impl Into<String>,
        email: Option<String>,
        phone: Option<String>,
        address: Option<String>,
        tax_id: Option<String>,
    ) -> Result<Self, CustomerError> {
        let now = Timestamp::now();
        let mut customer = Self {
            id: Uuid::now_v7(),
            code: String::new(),
            name: String::new(),
            email: None,
            phone: None,
            address: None,
            tax_id: None,
            is_active: true,
            created_at: now,
            updated_at: now,
        };
        customer.update(code, name, email, phone, address, tax_id, true)?;

        Ok(customer)
    }

    /// Memperbarui data customer. `is_active` ikut diubah agar bisa
    /// diaktifkan lagi.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        code: impl Into<String>,
        name: impl Into<String>,
        email: Option<String>,
        phone: Option<String>,
        address: Option<String>,
        tax_id: Option<String>,
        is_active: bool,
    ) -> Result<(), CustomerError> {
        let code = normalize_required(
            code.into(),
            MAX_CODE_LEN,
            CustomerError::EmptyCode,
            CustomerError::CodeTooLong,
        )?;
        let name = normalize_required(
            name.into(),
            MAX_NAME_LEN,
            CustomerError::EmptyName,
            CustomerError::NameTooLong,
        )?;
        let email = normalize_optional(email, MAX_EMAIL_LEN, CustomerError::EmailTooLong)?;
        if let Some(email) = &email
            && (!email.contains('@') || email.starts_with('@') || email.ends_with('@'))
        {
            return Err(CustomerError::InvalidEmail);
        }
        let phone = normalize_optional(phone, MAX_PHONE_LEN, CustomerError::PhoneTooLong)?;
        let address = normalize_optional(address, 0, CustomerError::AddressTooLong)?;
        let tax_id = normalize_optional(tax_id, MAX_TAX_ID_LEN, CustomerError::TaxIdTooLong)?;

        self.code = code;
        self.name = name;
        self.email = email;
        self.phone = phone;
        self.address = address;
        self.tax_id = tax_id;
        self.is_active = is_active;
        self.updated_at = Timestamp::now();

        Ok(())
    }

    /// Menonaktifkan customer tanpa menghapus barisnya.
    pub fn deactivate(&mut self) {
        self.is_active = false;
        self.updated_at = Timestamp::now();
    }
}

fn normalize_required(
    value: String,
    max: usize,
    empty: CustomerError,
    too_long: CustomerError,
) -> Result<String, CustomerError> {
    let value = value.trim().to_string();
    if value.is_empty() {
        return Err(empty);
    }
    if value.chars().count() > max {
        return Err(too_long);
    }

    Ok(value)
}

/// Teks opsional dirapikan; string kosong/spasi dianggap tidak diisi.
/// `max = 0` berarti tanpa batas panjang (kolom `TEXT`).
fn normalize_optional(
    value: Option<String>,
    max: usize,
    too_long: CustomerError,
) -> Result<Option<String>, CustomerError> {
    let value = value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty());
    if let Some(value) = &value
        && max > 0
        && value.chars().count() > max
    {
        return Err(too_long);
    }

    Ok(value)
}

/// Kesalahan aturan bisnis customer.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum CustomerError {
    #[error("kode customer wajib diisi")]
    EmptyCode,
    #[error("kode customer maksimal {MAX_CODE_LEN} karakter")]
    CodeTooLong,
    #[error("nama customer wajib diisi")]
    EmptyName,
    #[error("nama customer maksimal {MAX_NAME_LEN} karakter")]
    NameTooLong,
    #[error("email customer tidak valid")]
    InvalidEmail,
    #[error("email customer maksimal {MAX_EMAIL_LEN} karakter")]
    EmailTooLong,
    #[error("telepon customer maksimal {MAX_PHONE_LEN} karakter")]
    PhoneTooLong,
    #[error("alamat customer terlalu panjang")]
    AddressTooLong,
    #[error("NPWP customer maksimal {MAX_TAX_ID_LEN} karakter")]
    TaxIdTooLong,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn customer_baru_merapikan_spasi_dan_langsung_aktif() {
        let customer = Customer::new(
            "  CUST-001  ",
            "  Budi  ",
            Some("  budi@contoh.id  ".into()),
            Some("  0812  ".into()),
            Some("   ".into()),
            None,
        )
        .expect("data valid");

        assert_eq!(customer.code, "CUST-001");
        assert_eq!(customer.name, "Budi");
        assert_eq!(customer.email.as_deref(), Some("budi@contoh.id"));
        assert_eq!(customer.phone.as_deref(), Some("0812"));
        assert_eq!(customer.address, None);
        assert!(customer.is_active);
    }

    #[test]
    fn customer_menolak_kode_kosong() {
        let err = Customer::new("  ", "Budi", None, None, None, None)
            .expect_err("kode kosong harus ditolak");

        assert_eq!(err, CustomerError::EmptyCode);
    }

    #[test]
    fn customer_menolak_email_tanpa_at() {
        let err = Customer::new(
            "C1",
            "Budi",
            Some("budi.contoh.id".into()),
            None,
            None,
            None,
        )
        .expect_err("email tanpa @ harus ditolak");

        assert_eq!(err, CustomerError::InvalidEmail);
    }

    #[test]
    fn customer_menonaktifkan_dirinya() {
        let mut customer = Customer::new("C1", "Budi", None, None, None, None).expect("data valid");

        customer.deactivate();

        assert!(!customer.is_active);
    }
}
