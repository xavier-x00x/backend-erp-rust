use crate::domain::pos_session::PosSession;
use bigdecimal::BigDecimal;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

#[async_trait::async_trait]
pub trait PosSessionRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PosSession>, AppError>;
    /// Baca sesi terbuka milik register di dalam transaksi pemanggil.
    async fn find_open_by_register(
        &self,
        uow: &mut UnitOfWork<'_>,
        register_id: Uuid,
    ) -> Result<Option<PosSession>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<PosSession>, AppError>;
    /// Simpan sesi baru di dalam transaksi pemanggil.
    async fn create(&self, uow: &mut UnitOfWork<'_>, session: &PosSession) -> Result<(), AppError>;
    /// Baca di dalam transaksi pemanggil dan kunci barisnya.
    ///
    /// Dipakai tutup sesi agar dua request bersamaan tidak sama-sama lolos
    /// cek status `open`.
    async fn find_by_id_for_update(
        &self,
        uow: &mut UnitOfWork<'_>,
        id: Uuid,
    ) -> Result<Option<PosSession>, AppError>;
    /// Simpan perubahan sesi di dalam transaksi pemanggil.
    async fn update(&self, uow: &mut UnitOfWork<'_>, session: &PosSession) -> Result<(), AppError>;
    /// Tambah kas yang diharapkan (penjualan tunai) di dalam transaksi pemanggil.
    ///
    /// `409` bila sesi sudah ditutup, supaya uang tidak masuk ke sesi yang
    /// sudah dihitung selisihnya.
    async fn add_expected_cash(
        &self,
        uow: &mut UnitOfWork<'_>,
        id: Uuid,
        amount: &BigDecimal,
    ) -> Result<(), AppError>;
    /// Kurangi kas yang diharapkan (refund tunai) di dalam transaksi pemanggil.
    /// `409` bila sesi sudah ditutup.
    async fn subtract_expected_cash(
        &self,
        uow: &mut UnitOfWork<'_>,
        id: Uuid,
        amount: &BigDecimal,
    ) -> Result<(), AppError>;
}
