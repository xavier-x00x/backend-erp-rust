//! Registry pemroses per `entity_type`.
//!
//! Modul pemilik data (catalog, purchasing, finance) mengimplementasikan
//! [`ProposalProcessor`] dan mendaftarkannya ke registry saat aplikasi start.
//! Modul system tidak pernah menyentuh tabel modul lain.

use std::{collections::HashMap, sync::Arc};

use async_trait::async_trait;
use shared::error::AppError;
use uuid::Uuid;

/// Satu jenis entity yang bisa diajukan lewat maker-checker.
#[async_trait]
pub trait ProposalProcessor: Send + Sync {
    /// Merapikan payload mentah menjadi JSON yang disimpan di proposal.
    ///
    /// Dipanggil untuk `CREATE` dan `UPDATE`, saat pengajuan.
    async fn format_payload(
        &self,
        action_type: &str,
        raw_payload: &str,
    ) -> Result<String, AppError>;

    /// Menjalankan satu item `CREATE` saat proposal disetujui.
    async fn execute_create(&self, payload_json: &str) -> Result<(), AppError>;

    /// Menjalankan satu item `UPDATE` saat proposal disetujui.
    async fn execute_update(&self, entity_id: Uuid, payload_json: &str) -> Result<(), AppError>;

    /// Menjalankan satu item `DELETE` saat proposal disetujui.
    async fn execute_delete(&self, entity_id: Uuid) -> Result<(), AppError>;

    /// Salinan data sebelum perubahan, disimpan agar review bisa membandingkan.
    async fn snapshot(&self, entity_id: Uuid) -> Result<Option<String>, AppError>;
}

/// Kumpulan pemroses yang dikunci per `entity_type`.
#[derive(Default)]
pub struct ProposalRegistry {
    processors: HashMap<String, Arc<dyn ProposalProcessor>>,
}

impl ProposalRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Mendaftarkan pemroses; tipe disimpan huruf besar seperti domain.
    pub fn register(&mut self, entity_type: &str, processor: Arc<dyn ProposalProcessor>) {
        self.processors
            .insert(entity_type.trim().to_uppercase(), processor);
    }

    /// Mengembalikan `422` bila jenis entity belum punya pemroses.
    pub fn get(&self, entity_type: &str) -> Result<Arc<dyn ProposalProcessor>, AppError> {
        self.processors
            .get(&entity_type.trim().to_uppercase())
            .cloned()
            .ok_or_else(|| {
                AppError::validation(format!(
                    "entity_type {entity_type} belum didukung maker-checker"
                ))
            })
    }

    /// Jumlah pemroses terdaftar, dipakai test dan startup log.
    pub fn len(&self) -> usize {
        self.processors.len()
    }

    /// Benar bila registry masih kosong.
    pub fn is_empty(&self) -> bool {
        self.processors.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeProcessor;

    #[test]
    fn registry_menormalkan_nama_entity() {
        let mut registry = ProposalRegistry::new();
        registry.register(" product ", Arc::new(FakeProcessor::default()));

        assert!(registry.get("PRODUCT").is_ok());
        assert!(registry.get("Product").is_ok());
        assert_eq!(registry.len(), 1);
    }

    #[test]
    fn registry_menolak_entity_tidak_dikenal() {
        let registry = ProposalRegistry::new();

        assert!(matches!(
            registry.get("PRODUCT"),
            Err(AppError::Validation(_))
        ));
        assert!(registry.is_empty());
    }
}
