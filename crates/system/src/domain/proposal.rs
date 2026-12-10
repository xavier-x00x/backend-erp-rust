//! Entity proposal maker-checker dan aturan nomor referensinya.
//!
//! Satu proposal berisi satu atau lebih item. Setiap item disimpan bersama
//! `payload_json` supaya perubahan yang disetujui sama persis dengan yang
//! diajukan, walaupun data lain berubah di antaranya.

use jiff::Timestamp;
use uuid::Uuid;

/// Item menambah data baru.
pub const ACTION_CREATE: &str = "CREATE";
/// Item mengubah data yang ada; `entity_id` wajib ada.
pub const ACTION_UPDATE: &str = "UPDATE";
/// Item menonaktifkan data (bukan hapus fisik); `entity_id` wajib ada.
pub const ACTION_DELETE: &str = "DELETE";

/// Proposal menunggu review.
pub const STATUS_PENDING: &str = "PENDING";
/// Proposal sudah dijalankan.
pub const STATUS_APPROVED: &str = "APPROVED";
/// Proposal ditolak; belum dipakai endpoint mana pun.
pub const STATUS_REJECTED: &str = "REJECTED";

/// Panjang maksimum `entity_type`, sama dengan kolom database.
pub const MAX_ENTITY_TYPE_LEN: usize = 30;

/// Satu perubahan di dalam proposal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposalItem {
    pub id: Uuid,
    pub seq_no: i32,
    pub entity_id: Option<Uuid>,
    pub action_type: String,
    pub payload_json: String,
    pub snapshot_json: Option<String>,
}

/// Satu proposal beserta itemnya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proposal {
    pub id: Uuid,
    pub reference_number: String,
    pub entity_type: String,
    pub action_type: String,
    pub total_items: i32,
    pub status: String,
    pub proposed_by_id: Uuid,
    pub reviewed_by_id: Option<Uuid>,
    pub reviewed_at: Option<Timestamp>,
    pub reason: Option<String>,
    pub review_notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub items: Vec<ProposalItem>,
}

/// Data yang dibutuhkan untuk membuat proposal baru.
pub struct NewProposalItem {
    pub entity_id: Option<Uuid>,
    pub action_type: String,
    pub payload_json: String,
    pub snapshot_json: Option<String>,
}

impl Proposal {
    /// Menyusun proposal `PENDING`. Nomor referensi sudah dibuat pemanggil,
    /// karena butuh `NumberSequenceRepository`.
    pub fn new(
        reference_number: impl Into<String>,
        entity_type: &str,
        action_type: &str,
        proposed_by_id: Uuid,
        reason: Option<String>,
        items: Vec<NewProposalItem>,
    ) -> Result<Self, ProposalError> {
        let entity_type = normalize_entity_type(entity_type)?;
        let action_type = ensure_action(action_type)?;

        if items.is_empty() {
            return Err(ProposalError::EmptyItems);
        }

        let mut tersimpan = Vec::with_capacity(items.len());
        for (index, item) in items.into_iter().enumerate() {
            let action = ensure_action(&item.action_type)?;
            ensure_entity_id(&action, item.entity_id)?;
            ensure_payload(&item.payload_json)?;

            tersimpan.push(ProposalItem {
                id: Uuid::now_v7(),
                seq_no: i32::try_from(index + 1).map_err(|_| ProposalError::TooManyItems)?,
                entity_id: item.entity_id,
                action_type: action,
                payload_json: item.payload_json,
                snapshot_json: item.snapshot_json,
            });
        }

        let now = Timestamp::now();

        Ok(Self {
            id: Uuid::now_v7(),
            reference_number: reference_number.into(),
            entity_type,
            action_type,
            total_items: i32::try_from(tersimpan.len()).map_err(|_| ProposalError::TooManyItems)?,
            status: STATUS_PENDING.to_string(),
            proposed_by_id,
            reviewed_by_id: None,
            reviewed_at: None,
            reason,
            review_notes: None,
            created_at: now,
            updated_at: now,
            items: tersimpan,
        })
    }

    /// Hanya proposal `PENDING` yang boleh diproses.
    pub fn ensure_pending(&self) -> Result<(), ProposalError> {
        if self.status == STATUS_PENDING {
            Ok(())
        } else {
            Err(ProposalError::NotPending)
        }
    }

    /// Menandai proposal disetujui beserta nama reviewer dan waktunya.
    pub fn approve(&mut self, reviewed_by_id: Uuid) {
        self.status = STATUS_APPROVED.to_string();
        self.reviewed_by_id = Some(reviewed_by_id);
        self.reviewed_at = Some(Timestamp::now());
        self.updated_at = Timestamp::now();
    }
}

/// `entity_type` disimpan huruf besar agar cocok dengan kunci registry.
pub fn normalize_entity_type(raw: &str) -> Result<String, ProposalError> {
    let value = raw.trim().to_uppercase();

    if value.is_empty() {
        return Err(ProposalError::EmptyEntityType);
    }
    if value.chars().count() > MAX_ENTITY_TYPE_LEN {
        return Err(ProposalError::EntityTypeTooLong);
    }
    if !value
        .chars()
        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
    {
        return Err(ProposalError::InvalidEntityType);
    }

    Ok(value)
}

/// Memastikan `action_type` salah satu dari tiga nilai yang dikenal.
pub fn ensure_action(raw: &str) -> Result<String, ProposalError> {
    let value = raw.trim().to_uppercase();

    match value.as_str() {
        ACTION_CREATE | ACTION_UPDATE | ACTION_DELETE => Ok(value),
        _ => Err(ProposalError::UnknownAction),
    }
}

fn ensure_entity_id(action: &str, entity_id: Option<Uuid>) -> Result<(), ProposalError> {
    if action != ACTION_CREATE && entity_id.is_none() {
        return Err(ProposalError::MissingEntityId);
    }

    Ok(())
}

fn ensure_payload(payload: &str) -> Result<(), ProposalError> {
    if payload.trim().is_empty() {
        return Err(ProposalError::EmptyPayload);
    }
    if serde_json::from_str::<serde_json::Value>(payload).is_err() {
        return Err(ProposalError::InvalidPayload);
    }

    Ok(())
}

/// Prefix nomor referensi untuk satu jenis entity.
///
/// Sama dengan `GetEntityPrefix` di Go; tipe yang tidak dikenal memakai tiga
/// huruf pertamanya.
pub fn entity_prefix(entity_type: &str) -> String {
    match entity_type {
        "PRODUCT" => "PRD".to_string(),
        "PRODUCT_PRICE" => "PRC".to_string(),
        "PRODUCT_UOM_CONVERSION" => "PUC".to_string(),
        "SUPPLIER" => "SUP".to_string(),
        "PRODUCT_SUPPLIER" => "PSP".to_string(),
        "CHART_OF_ACCOUNT" => "COA".to_string(),
        "TAX" => "TAX".to_string(),
        lain => lain.chars().take(3).collect(),
    }
}

/// Periode nomor urut dalam bentuk `YYMM` (UTC).
pub fn period_of(ts: Timestamp) -> String {
    let tanggal = ts
        .in_tz("UTC")
        .expect("UTC selalu zona waktu yang valid")
        .date();

    format!(
        "{:02}{:02}",
        tanggal.year().rem_euclid(100),
        tanggal.month()
    )
}

/// Nomor referensi lengkap, mis. `PRD/2601/00001`.
pub fn format_reference_number(prefix: &str, period: &str, seq: i32) -> String {
    format!("{prefix}/{period}/{seq:05}")
}

/// Kesalahan aturan bisnis proposal.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ProposalError {
    #[error("entity_type wajib diisi")]
    EmptyEntityType,
    #[error("entity_type maksimal {MAX_ENTITY_TYPE_LEN} karakter")]
    EntityTypeTooLong,
    #[error("entity_type hanya boleh huruf, angka, dan garis bawah")]
    InvalidEntityType,
    #[error("action_type harus CREATE, UPDATE, atau DELETE")]
    UnknownAction,
    #[error("proposal minimal memiliki satu item")]
    EmptyItems,
    #[error("proposal memiliki terlalu banyak item")]
    TooManyItems,
    #[error("action UPDATE dan DELETE wajib menyertakan entity_id")]
    MissingEntityId,
    #[error("payload_json wajib diisi")]
    EmptyPayload,
    #[error("payload_json bukan JSON yang valid")]
    InvalidPayload,
    #[error("proposal tidak berstatus PENDING")]
    NotPending,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(action: &str) -> NewProposalItem {
        NewProposalItem {
            entity_id: (action != ACTION_CREATE).then(Uuid::now_v7),
            action_type: action.to_string(),
            payload_json: r#"{"name":"Produk A"}"#.to_string(),
            snapshot_json: None,
        }
    }

    #[test]
    fn proposal_baru_berstatus_pending_dan_menomori_item() {
        let proposal = Proposal::new(
            "PRD/2601/00001",
            " product ",
            ACTION_CREATE,
            Uuid::now_v7(),
            Some("tambah produk".into()),
            vec![item(ACTION_CREATE), item(ACTION_CREATE)],
        )
        .expect("proposal valid");

        assert_eq!(proposal.entity_type, "PRODUCT");
        assert_eq!(proposal.total_items, 2);
        assert_eq!(proposal.status, STATUS_PENDING);
        assert_eq!(proposal.items[0].seq_no, 1);
        assert_eq!(proposal.items[1].seq_no, 2);
        assert!(proposal.items[0].id != proposal.items[1].id);
    }

    #[test]
    fn proposal_menolak_daftar_item_kosong() {
        let err = Proposal::new(
            "PRD/2601/00001",
            "PRODUCT",
            ACTION_CREATE,
            Uuid::now_v7(),
            None,
            Vec::new(),
        )
        .expect_err("item kosong harus ditolak");

        assert_eq!(err, ProposalError::EmptyItems);
    }

    #[test]
    fn proposal_menolak_action_tidak_dikenal() {
        let err = Proposal::new(
            "PRD/2601/00001",
            "PRODUCT",
            "HAPUS",
            Uuid::now_v7(),
            None,
            vec![item(ACTION_CREATE)],
        )
        .expect_err("action tidak dikenal harus ditolak");

        assert_eq!(err, ProposalError::UnknownAction);
    }

    #[test]
    fn update_tanpa_entity_id_ditolak() {
        let item = NewProposalItem {
            entity_id: None,
            action_type: ACTION_UPDATE.into(),
            payload_json: "{}".into(),
            snapshot_json: None,
        };

        let err = Proposal::new(
            "PRD/2601/00001",
            "PRODUCT",
            ACTION_UPDATE,
            Uuid::now_v7(),
            None,
            vec![item],
        )
        .expect_err("update tanpa entity_id harus ditolak");

        assert_eq!(err, ProposalError::MissingEntityId);
    }

    #[test]
    fn payload_bukan_json_ditolak() {
        let item = NewProposalItem {
            entity_id: None,
            action_type: ACTION_CREATE.into(),
            payload_json: "bukan json".into(),
            snapshot_json: None,
        };

        let err = Proposal::new(
            "PRD/2601/00001",
            "PRODUCT",
            ACTION_CREATE,
            Uuid::now_v7(),
            None,
            vec![item],
        )
        .expect_err("payload rusak harus ditolak");

        assert_eq!(err, ProposalError::InvalidPayload);
    }

    #[test]
    fn proposal_selesai_tidak_bisa_disetujui_lagi() {
        let mut proposal = Proposal::new(
            "PRD/2601/00001",
            "PRODUCT",
            ACTION_CREATE,
            Uuid::now_v7(),
            None,
            vec![item(ACTION_CREATE)],
        )
        .expect("proposal valid");
        let reviewer = Uuid::now_v7();

        proposal.approve(reviewer);

        assert_eq!(proposal.status, STATUS_APPROVED);
        assert_eq!(proposal.reviewed_by_id, Some(reviewer));
        assert!(proposal.reviewed_at.is_some());
        assert_eq!(proposal.ensure_pending(), Err(ProposalError::NotPending));
    }

    #[test]
    fn prefix_dan_periode_membentuk_nomor_referensi() {
        let ts = Timestamp::from_second(1_767_225_600).expect("detik valid");

        assert_eq!(entity_prefix("PRODUCT"), "PRD");
        assert_eq!(entity_prefix("PRICE_LIST"), "PRI");
        assert_eq!(
            format_reference_number("PRD", &period_of(ts), 7),
            "PRD/2601/00007"
        );
    }

    #[test]
    fn entity_type_menolak_karakter_aneh() {
        assert_eq!(
            normalize_entity_type("PRODUCT;DROP"),
            Err(ProposalError::InvalidEntityType)
        );
        assert_eq!(
            normalize_entity_type("   "),
            Err(ProposalError::EmptyEntityType)
        );
    }
}
