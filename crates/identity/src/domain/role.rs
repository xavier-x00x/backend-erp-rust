//! Entity `Role` dan `Permission` beserta aturan penamaannya.

use jiff::Timestamp;
use uuid::Uuid;

/// Panjang maksimum nama role, sama dengan `roles.name VARCHAR(50)`.
pub const MAX_ROLE_NAME_LEN: usize = 50;

/// Panjang maksimum nama permission, sama dengan `permissions.name VARCHAR(100)`.
pub const MAX_PERMISSION_NAME_LEN: usize = 100;

/// Panjang maksimum kode permission, sama dengan `permissions.code VARCHAR(100)`.
pub const MAX_PERMISSION_CODE_LEN: usize = 100;

/// Role beserta kode permission yang dimilikinya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Role {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    /// Kode permission, diurutkan agar response stabil.
    pub permissions: Vec<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Role {
    /// Membuat role baru tanpa permission.
    pub fn new(name: impl Into<String>, description: Option<String>) -> Result<Self, RoleError> {
        let name = normalize_text(name.into(), MAX_ROLE_NAME_LEN)
            .map_err(|_| RoleError::NameTooLong)?
            .ok_or(RoleError::EmptyName)?;
        let now = Timestamp::now();

        Ok(Self {
            id: Uuid::now_v7(),
            name,
            description: normalize_description(description),
            permissions: Vec::new(),
            created_at: now,
            updated_at: now,
        })
    }

    /// Mengganti nama dan deskripsi role. Daftar permission tidak berubah.
    pub fn update(
        &mut self,
        name: impl Into<String>,
        description: Option<String>,
    ) -> Result<(), RoleError> {
        let name = normalize_text(name.into(), MAX_ROLE_NAME_LEN)
            .map_err(|_| RoleError::NameTooLong)?
            .ok_or(RoleError::EmptyName)?;

        self.name = name;
        self.description = normalize_description(description);
        self.updated_at = Timestamp::now();

        Ok(())
    }
}

/// Permission satu aksi, dirujuk dari `role_permissions`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Permission {
    pub id: Uuid,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Permission {
    /// Membuat permission baru. Kode dinormalisasi ke huruf kecil tanpa spasi
    /// karena dipakai di `AuthUser` dan pengecekan `role_permissions`.
    pub fn new(
        name: impl Into<String>,
        code: impl AsRef<str>,
        description: Option<String>,
    ) -> Result<Self, RoleError> {
        let name = normalize_text(name.into(), MAX_PERMISSION_NAME_LEN)
            .map_err(|_| RoleError::PermissionNameTooLong)?
            .ok_or(RoleError::EmptyPermissionName)?;
        let code = normalize_code(code.as_ref())?;
        let now = Timestamp::now();

        Ok(Self {
            id: Uuid::now_v7(),
            name,
            code,
            description: normalize_description(description),
            created_at: now,
            updated_at: now,
        })
    }

    /// Mengganti nama, kode, dan deskripsi permission.
    pub fn update(
        &mut self,
        name: impl Into<String>,
        code: impl AsRef<str>,
        description: Option<String>,
    ) -> Result<(), RoleError> {
        let name = normalize_text(name.into(), MAX_PERMISSION_NAME_LEN)
            .map_err(|_| RoleError::PermissionNameTooLong)?
            .ok_or(RoleError::EmptyPermissionName)?;

        self.name = name;
        self.code = normalize_code(code.as_ref())?;
        self.description = normalize_description(description);
        self.updated_at = Timestamp::now();

        Ok(())
    }
}

/// Trim deskripsi; teks kosong disimpan sebagai `NULL`.
fn normalize_description(description: Option<String>) -> Option<String> {
    description
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

/// Merapikan daftar kode permission: trim, huruf kecil, buang kosong, dan
/// deduplikasi. Tanpa deduplikasi, `INSERT` ke `role_permissions` akan gagal
/// karena primary key gabungan.
pub fn normalize_codes(codes: &[String]) -> Vec<String> {
    let mut hasil: Vec<String> = codes
        .iter()
        .map(|code| code.trim().to_lowercase())
        .filter(|code| !code.is_empty())
        .collect();

    hasil.sort();
    hasil.dedup();
    hasil
}

fn normalize_code(raw: &str) -> Result<String, RoleError> {
    let code = raw.trim().to_lowercase();

    if code.is_empty() {
        return Err(RoleError::EmptyCode);
    }
    if code.chars().count() > MAX_PERMISSION_CODE_LEN {
        return Err(RoleError::CodeTooLong);
    }
    if code.contains(char::is_whitespace) {
        return Err(RoleError::CodeInvalid);
    }

    Ok(code)
}

/// `Ok(Some)` bila ada isi, `Ok(None)` bila kosong, `Err(())` bila kepanjangan.
fn normalize_text(value: String, max_len: usize) -> Result<Option<String>, ()> {
    let value = value.trim().to_string();

    if value.is_empty() {
        return Ok(None);
    }
    if value.chars().count() > max_len {
        return Err(());
    }

    Ok(Some(value))
}

/// Kesalahan aturan bisnis role dan permission.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum RoleError {
    #[error("nama role wajib diisi")]
    EmptyName,
    #[error("nama role maksimal {MAX_ROLE_NAME_LEN} karakter")]
    NameTooLong,
    #[error("nama permission wajib diisi")]
    EmptyPermissionName,
    #[error("nama permission maksimal {MAX_PERMISSION_NAME_LEN} karakter")]
    PermissionNameTooLong,
    #[error("kode permission wajib diisi")]
    EmptyCode,
    #[error("kode permission maksimal {MAX_PERMISSION_CODE_LEN} karakter")]
    CodeTooLong,
    #[error("kode permission tidak boleh mengandung spasi")]
    CodeInvalid,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_baru_tanpa_permission() {
        let role = Role::new("  kasir ", None).expect("nama valid");

        assert_eq!(role.name, "kasir");
        assert!(role.permissions.is_empty());
    }

    #[test]
    fn update_role_mengganti_nama_dan_deskripsi() {
        let mut role = Role::new("kasir", Some("operator POS".into())).expect("nama valid");

        role.update("  supervisor ", Some("   ".into()))
            .expect("update valid");

        assert_eq!(role.name, "supervisor");
        assert_eq!(role.description, None);
    }

    #[test]
    fn role_menolak_nama_kosong() {
        assert_eq!(Role::new("   ", None), Err(RoleError::EmptyName));
    }

    #[test]
    fn permission_menormalkan_kode() {
        let permission =
            Permission::new("Kelola user", " Identity.User.Manage ", None).expect("kode valid");

        assert_eq!(permission.code, "identity.user.manage");
    }

    #[test]
    fn kode_permission_duplikat_dan_kosong_dibuang() {
        let codes = normalize_codes(&[
            " identity.user.read ".into(),
            "".into(),
            "IDENTITY.USER.READ".into(),
            "identity.user.manage".into(),
        ]);

        assert_eq!(
            codes,
            vec![
                "identity.user.manage".to_string(),
                "identity.user.read".to_string()
            ]
        );
    }
}
