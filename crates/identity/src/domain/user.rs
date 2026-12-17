//! Entity `User` dan aturan identitasnya.
//!
//! Password **sudah** berbentuk hash saat masuk ke domain, karena `bcrypt`
//! adalah detail infrastruktur (rules.md bagian 3).

use jiff::Timestamp;
use uuid::Uuid;

/// Panjang maksimum email, sama dengan kolom `users.email VARCHAR(255)`.
pub const MAX_EMAIL_LEN: usize = 255;

/// Panjang maksimum nama lengkap, sama dengan `users.full_name VARCHAR(255)`.
pub const MAX_NAME_LEN: usize = 255;

/// Panjang maksimum nama role, sama dengan `users.role VARCHAR(50)`.
pub const MAX_ROLE_LEN: usize = 50;

/// Panjang minimum password baru (aturan bisnis, bukan batas bcrypt).
pub const MIN_PASSWORD_LEN: usize = 8;

/// Role default untuk user baru; `admin` selalu lolos cek permission.
pub const DEFAULT_ROLE: &str = "user";

/// Satu baris `users` dalam bentuk domain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub full_name: Option<String>,
    pub is_active: bool,
    pub role: String,
    pub store_id: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    /// Membuat user baru yang langsung aktif.
    ///
    /// Email dinormalisasi (trim + huruf kecil) agar `uq_users_email` dan
    /// pencarian saat login memakai bentuk yang sama.
    pub fn new(
        email: impl AsRef<str>,
        password_hash: impl Into<String>,
        full_name: Option<String>,
        role: Option<String>,
    ) -> Result<Self, UserError> {
        let email = normalize_email(email.as_ref())?;
        let role = match role {
            Some(role) => normalize_role(&role)?,
            None => DEFAULT_ROLE.to_string(),
        };
        let full_name = normalize_full_name(full_name)?;
        let now = Timestamp::now();

        Ok(Self {
            id: Uuid::now_v7(),
            email,
            password_hash: password_hash.into(),
            full_name,
            is_active: true,
            role,
            store_id: None,
            created_at: now,
            updated_at: now,
        })
    }

    /// Mengubah profil. `None` berarti field itu tidak diubah; string kosong
    /// pada `full_name` berarti namanya dikosongkan.
    pub fn update_profile(
        &mut self,
        full_name: Option<String>,
        role: Option<String>,
    ) -> Result<(), UserError> {
        if let Some(role) = role {
            self.role = normalize_role(&role)?;
        }
        if full_name.is_some() {
            self.full_name = normalize_full_name(full_name)?;
        }

        self.updated_at = Timestamp::now();
        Ok(())
    }

    /// Mengganti hash password. Pemanggil sudah memverifikasi password lama.
    pub fn replace_password(&mut self, password_hash: impl Into<String>) {
        self.password_hash = password_hash.into();
        self.updated_at = Timestamp::now();
    }

    /// Menonaktifkan user tanpa menghapus barisnya (jejak audit tetap ada).
    pub fn deactivate(&mut self) {
        self.is_active = false;
        self.updated_at = Timestamp::now();
    }

    /// Mengaktifkan kembali user yang sebelumnya dinonaktifkan.
    pub fn activate(&mut self) {
        self.is_active = true;
        self.updated_at = Timestamp::now();
    }

    /// User nonaktif tidak boleh login.
    pub fn can_login(&self) -> bool {
        self.is_active
    }
}

/// Email dinormalisasi ke huruf kecil supaya tidak ada dua akun yang hanya
/// berbeda kapitalisasi.
pub fn normalize_email(raw: &str) -> Result<String, UserError> {
    let email = raw.trim().to_lowercase();

    if email.is_empty() {
        return Err(UserError::EmptyEmail);
    }
    if email.chars().count() > MAX_EMAIL_LEN {
        return Err(UserError::EmailTooLong);
    }
    if !is_valid_email(&email) {
        return Err(UserError::InvalidEmail);
    }

    Ok(email)
}

fn is_valid_email(email: &str) -> bool {
    if email.contains(char::is_whitespace) {
        return false;
    }

    // Cukup satu `@`, ada isi di kiri dan kanan, dan domain punya titik.
    let mut parts = email.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };

    !local.is_empty() && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.')
}

/// Nama role disimpan huruf kecil karena dicocokkan dengan `roles.name` dan
/// `PermissionChecker` memakai perbandingan persis untuk role `admin`.
pub fn normalize_role(raw: &str) -> Result<String, UserError> {
    let role = raw.trim().to_lowercase();

    if role.is_empty() {
        return Err(UserError::EmptyRole);
    }
    if role.chars().count() > MAX_ROLE_LEN {
        return Err(UserError::RoleTooLong);
    }

    Ok(role)
}

/// Nama lengkap opsional: spasi saja dianggap kosong.
pub fn normalize_full_name(value: Option<String>) -> Result<Option<String>, UserError> {
    let Some(value) = value else {
        return Ok(None);
    };
    let value = value.trim().to_string();

    if value.is_empty() {
        return Ok(None);
    }
    if value.chars().count() > MAX_NAME_LEN {
        return Err(UserError::NameTooLong);
    }

    Ok(Some(value))
}

/// Memeriksa aturan bisnis password baru sebelum di-hash.
pub fn ensure_password(plain: &str) -> Result<(), UserError> {
    if plain.trim().chars().count() < MIN_PASSWORD_LEN {
        return Err(UserError::PasswordTooShort);
    }

    Ok(())
}

/// Kesalahan aturan bisnis user.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum UserError {
    #[error("email wajib diisi")]
    EmptyEmail,
    #[error("format email tidak valid")]
    InvalidEmail,
    #[error("email maksimal {MAX_EMAIL_LEN} karakter")]
    EmailTooLong,
    #[error("role wajib diisi")]
    EmptyRole,
    #[error("role maksimal {MAX_ROLE_LEN} karakter")]
    RoleTooLong,
    #[error("nama maksimal {MAX_NAME_LEN} karakter")]
    NameTooLong,
    #[error("password minimal {MIN_PASSWORD_LEN} karakter")]
    PasswordTooShort,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_baru_menormalkan_email_dan_role() {
        let user = User::new("  Budi@Contoh.COM ", "hash", None, None).expect("data valid");

        assert_eq!(user.email, "budi@contoh.com");
        assert_eq!(user.role, DEFAULT_ROLE);
        assert!(user.is_active);
    }

    #[test]
    fn user_menolak_email_tidak_valid() {
        assert_eq!(normalize_email("bukan-email"), Err(UserError::InvalidEmail));
        assert_eq!(normalize_email("a@b"), Err(UserError::InvalidEmail));
        assert_eq!(normalize_email("   "), Err(UserError::EmptyEmail));
    }

    #[test]
    fn user_menonaktifkan_diri_dan_tidak_bisa_login() {
        let mut user = User::new("budi@contoh.com", "hash", None, None).expect("data valid");

        user.deactivate();

        assert!(!user.is_active);
        assert!(!user.can_login());
    }

    #[test]
    fn password_pendek_ditolak() {
        assert_eq!(ensure_password("1234567"), Err(UserError::PasswordTooShort));
        assert!(ensure_password("12345678").is_ok());
    }
}
