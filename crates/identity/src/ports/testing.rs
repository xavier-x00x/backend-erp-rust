//! Implementasi palsu repository untuk test unit tanpa database.

use std::sync::Mutex;

use jiff::Timestamp;
use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::{
        role::{Permission, Role},
        user::User,
    },
    ports::{
        pin_repository::{PinRepository, PinState},
        role_repository::RoleRepository,
        session_repository::{Session, SessionRepository},
        user_repository::{UserFilter, UserRepository},
    },
};

/// Repository PIN in-memory. Bukan untuk produksi.
///
/// Berbeda dari implementasi sqlx, repository ini tidak membedakan user yang
/// tidak ada dari user yang belum punya PIN.
#[derive(Default)]
pub struct FakePinRepository {
    pins: Mutex<Vec<(Uuid, PinState)>>,
}

impl FakePinRepository {
    /// Membuat repository kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Menyimpan hash PIN tanpa aturan bisnis, untuk menyiapkan data test.
    pub fn seed_pin(&self, user_id: Uuid, pin_hash: &str) {
        self.pins.lock().expect("mutex test tidak poison").push((
            user_id,
            PinState {
                pin_hash: pin_hash.to_string(),
                failed_attempts: 0,
                locked_until: None,
            },
        ));
    }
}

#[async_trait::async_trait]
impl PinRepository for FakePinRepository {
    async fn find_pin_state(&self, user_id: Uuid) -> Result<Option<PinState>, AppError> {
        let pins = self.pins.lock().expect("mutex test tidak poison");

        Ok(pins
            .iter()
            .find(|(id, _)| *id == user_id)
            .map(|(_, state)| state.clone()))
    }

    async fn set_pin_hash(&self, user_id: Uuid, pin_hash: &str) -> Result<(), AppError> {
        let mut pins = self.pins.lock().expect("mutex test tidak poison");

        let baru = PinState {
            pin_hash: pin_hash.to_string(),
            failed_attempts: 0,
            locked_until: None,
        };

        match pins.iter_mut().find(|(id, _)| *id == user_id) {
            Some(slot) => slot.1 = baru,
            None => pins.push((user_id, baru)),
        }

        Ok(())
    }

    async fn record_pin_attempt(
        &self,
        user_id: Uuid,
        failed_attempts: u32,
        locked_until: Option<Timestamp>,
    ) -> Result<(), AppError> {
        let mut pins = self.pins.lock().expect("mutex test tidak poison");

        if let Some(slot) = pins.iter_mut().find(|(id, _)| *id == user_id) {
            slot.1.failed_attempts = failed_attempts;
            slot.1.locked_until = locked_until;
        }

        Ok(())
    }
}

/// Repository user in-memory. Bukan untuk produksi.
#[derive(Default)]
pub struct FakeUserRepository {
    users: Mutex<Vec<User>>,
}

impl FakeUserRepository {
    /// Membuat repository kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Jumlah user tersimpan, dipakai assertion test.
    pub fn len(&self) -> usize {
        self.users.lock().expect("mutex test tidak poison").len()
    }

    /// Benar bila belum ada user tersimpan.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Menyimpan user tanpa aturan bisnis, untuk menyiapkan data test.
    pub fn seed(&self, user: User) {
        self.users
            .lock()
            .expect("mutex test tidak poison")
            .push(user);
    }
}

#[async_trait::async_trait]
impl UserRepository for FakeUserRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, AppError> {
        let users = self.users.lock().expect("mutex test tidak poison");

        Ok(users.iter().find(|user| user.id == id).cloned())
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, AppError> {
        let email = email.trim().to_lowercase();
        let users = self.users.lock().expect("mutex test tidak poison");

        Ok(users.iter().find(|user| user.email == email).cloned())
    }

    async fn list(
        &self,
        filter: &UserFilter,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<User>, AppError> {
        let users = self.users.lock().expect("mutex test tidak poison");

        Ok(filter_users(&users, filter)
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }

    async fn count(&self, filter: &UserFilter) -> Result<u64, AppError> {
        let users = self.users.lock().expect("mutex test tidak poison");

        Ok(filter_users(&users, filter).count() as u64)
    }

    async fn create(&self, user: &User) -> Result<(), AppError> {
        let mut users = self.users.lock().expect("mutex test tidak poison");

        if users.iter().any(|lain| lain.email == user.email) {
            return Err(AppError::conflict("email sudah terdaftar"));
        }

        users.push(user.clone());
        Ok(())
    }

    async fn update_profile(&self, user: &User) -> Result<(), AppError> {
        let mut users = self.users.lock().expect("mutex test tidak poison");
        let slot = users
            .iter_mut()
            .find(|lain| lain.id == user.id)
            .ok_or_else(|| AppError::not_found("user tidak ditemukan"))?;

        *slot = user.clone();
        Ok(())
    }

    async fn update_password(&self, user: &User) -> Result<(), AppError> {
        self.update_profile(user).await
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let mut users = self.users.lock().expect("mutex test tidak poison");
        let user = users
            .iter_mut()
            .find(|user| user.id == id)
            .ok_or_else(|| AppError::not_found("user tidak ditemukan"))?;

        user.is_active = active;
        user.updated_at = Timestamp::now();
        Ok(())
    }
}

fn filter_users<'a>(users: &'a [User], filter: &'a UserFilter) -> impl Iterator<Item = &'a User> {
    users
        .iter()
        .filter(move |user| filter.is_active.is_none_or(|aktif| user.is_active == aktif))
        .filter(move |user| filter.role.as_ref().is_none_or(|role| &user.role == role))
}

/// Repository sesi in-memory.
#[derive(Default)]
pub struct FakeSessionRepository {
    sessions: Mutex<Vec<Session>>,
}

impl FakeSessionRepository {
    /// Membuat repository kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Jumlah sesi tersimpan.
    pub fn len(&self) -> usize {
        self.sessions.lock().expect("mutex test tidak poison").len()
    }

    /// Benar bila belum ada sesi.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[async_trait::async_trait]
impl SessionRepository for FakeSessionRepository {
    async fn create(&self, session: &Session) -> Result<(), AppError> {
        self.sessions
            .lock()
            .expect("mutex test tidak poison")
            .push(session.clone());

        Ok(())
    }

    async fn find_by_token_hash(&self, token_hash: &str) -> Result<Option<Session>, AppError> {
        let sessions = self.sessions.lock().expect("mutex test tidak poison");

        Ok(sessions
            .iter()
            .find(|session| session.token_hash == token_hash)
            .cloned())
    }

    async fn revoke_by_token_hash(&self, token_hash: &str) -> Result<bool, AppError> {
        let mut sessions = self.sessions.lock().expect("mutex test tidak poison");

        match sessions
            .iter_mut()
            .find(|session| session.token_hash == token_hash && session.revoked_at.is_none())
        {
            Some(session) => {
                session.revoked_at = Some(Timestamp::now());
                Ok(true)
            }
            None => Ok(false),
        }
    }

    async fn purge_inactive(&self) -> Result<u64, AppError> {
        let mut sessions = self.sessions.lock().expect("mutex test tidak poison");
        let sekarang = Timestamp::now();
        let sebelum = sessions.len();

        sessions.retain(|session| session.revoked_at.is_none() && session.expires_at > sekarang);

        Ok((sebelum - sessions.len()) as u64)
    }
}

/// Repository role & permission in-memory.
#[derive(Default)]
pub struct FakeRoleRepository {
    roles: Mutex<Vec<Role>>,
    permissions: Mutex<Vec<Permission>>,
}

impl FakeRoleRepository {
    /// Membuat repository kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Menambah role tanpa aturan bisnis, untuk menyiapkan data test.
    pub fn seed_role(&self, role: Role) {
        self.roles
            .lock()
            .expect("mutex test tidak poison")
            .push(role);
    }

    /// Menambah permission tanpa aturan bisnis, untuk menyiapkan data test.
    pub fn seed_permission(&self, permission: Permission) {
        self.permissions
            .lock()
            .expect("mutex test tidak poison")
            .push(permission);
    }
}

#[async_trait::async_trait]
impl RoleRepository for FakeRoleRepository {
    async fn list_roles(&self) -> Result<Vec<Role>, AppError> {
        let mut roles = self.roles.lock().expect("mutex test tidak poison").clone();
        roles.sort_by(|a, b| a.name.cmp(&b.name));

        Ok(roles)
    }

    async fn find_role_by_id(&self, id: Uuid) -> Result<Option<Role>, AppError> {
        let roles = self.roles.lock().expect("mutex test tidak poison");

        Ok(roles.iter().find(|role| role.id == id).cloned())
    }

    async fn create_role(&self, role: &Role) -> Result<(), AppError> {
        let mut roles = self.roles.lock().expect("mutex test tidak poison");

        if roles.iter().any(|lain| lain.name == role.name) {
            return Err(AppError::conflict("nama role sudah dipakai"));
        }

        roles.push(role.clone());
        Ok(())
    }

    async fn update_role(
        &self,
        _uow: &mut shared::uow::UnitOfWork<'_>,
        role: &Role,
    ) -> Result<(), AppError> {
        let mut roles = self.roles.lock().expect("mutex test tidak poison");

        if roles
            .iter()
            .any(|lain| lain.id != role.id && lain.name == role.name)
        {
            return Err(AppError::conflict("nama role sudah dipakai"));
        }

        let slot = roles
            .iter_mut()
            .find(|lain| lain.id == role.id)
            .ok_or_else(|| AppError::not_found("role tidak ditemukan"))?;

        *slot = role.clone();
        Ok(())
    }

    async fn delete_role(
        &self,
        _uow: &mut shared::uow::UnitOfWork<'_>,
        id: Uuid,
    ) -> Result<(), AppError> {
        let mut roles = self.roles.lock().expect("mutex test tidak poison");
        let posisi = roles
            .iter()
            .position(|role| role.id == id)
            .ok_or_else(|| AppError::not_found("role tidak ditemukan"))?;

        roles.remove(posisi);
        Ok(())
    }

    async fn set_role_permissions(
        &self,
        _uow: &mut shared::uow::UnitOfWork<'_>,
        role_id: Uuid,
        codes: &[String],
    ) -> Result<(), AppError> {
        let permissions = self
            .permissions
            .lock()
            .expect("mutex test tidak poison")
            .clone();

        for code in codes {
            if !permissions
                .iter()
                .any(|permission| &permission.code == code)
            {
                return Err(AppError::validation(format!(
                    "permission {code} tidak dikenal"
                )));
            }
        }

        let mut roles = self.roles.lock().expect("mutex test tidak poison");
        let role = roles
            .iter_mut()
            .find(|role| role.id == role_id)
            .ok_or_else(|| AppError::not_found("role tidak ditemukan"))?;

        role.permissions = codes.to_vec();
        role.updated_at = Timestamp::now();
        Ok(())
    }

    async fn list_permissions(&self) -> Result<Vec<Permission>, AppError> {
        let mut permissions = self
            .permissions
            .lock()
            .expect("mutex test tidak poison")
            .clone();
        permissions.sort_by(|a, b| a.code.cmp(&b.code));

        Ok(permissions)
    }

    async fn find_permission_by_id(&self, id: Uuid) -> Result<Option<Permission>, AppError> {
        let permissions = self.permissions.lock().expect("mutex test tidak poison");

        Ok(permissions
            .iter()
            .find(|permission| permission.id == id)
            .cloned())
    }

    async fn create_permission(&self, permission: &Permission) -> Result<(), AppError> {
        let mut permissions = self.permissions.lock().expect("mutex test tidak poison");

        if permissions
            .iter()
            .any(|lain| lain.code == permission.code || lain.name == permission.name)
        {
            return Err(AppError::conflict("kode permission sudah dipakai"));
        }

        permissions.push(permission.clone());
        Ok(())
    }

    async fn update_permission(&self, permission: &Permission) -> Result<(), AppError> {
        let mut permissions = self.permissions.lock().expect("mutex test tidak poison");

        if permissions.iter().any(|lain| {
            lain.id != permission.id
                && (lain.code == permission.code || lain.name == permission.name)
        }) {
            return Err(AppError::conflict(
                "nama atau kode permission sudah dipakai",
            ));
        }

        let slot = permissions
            .iter_mut()
            .find(|lain| lain.id == permission.id)
            .ok_or_else(|| AppError::not_found("permission tidak ditemukan"))?;

        *slot = permission.clone();
        Ok(())
    }

    async fn delete_permission(
        &self,
        _uow: &mut shared::uow::UnitOfWork<'_>,
        id: Uuid,
    ) -> Result<(), AppError> {
        let mut permissions = self.permissions.lock().expect("mutex test tidak poison");
        let posisi = permissions
            .iter()
            .position(|permission| permission.id == id)
            .ok_or_else(|| AppError::not_found("permission tidak ditemukan"))?;

        permissions.remove(posisi);
        Ok(())
    }
}
