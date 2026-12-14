//! Test integrasi alur proposal terhadap MySQL lokal `noto_test`.
//!
//! Memakai `entity_type` uji `SYS_TEST` (prefix `SYS`) dan user berprefix
//! `sys-` supaya tidak mengganggu data test lain.

use std::sync::Arc;

use serial_test::serial;
use shared::error::AppError;
use sqlx::MySqlPool;
use system::{
    cqrs::commands::{
        approve::{ApproveProposalCommand, ApproveProposalHandler},
        submit::{SubmitItem, SubmitProposalCommand, SubmitProposalHandler},
    },
    domain::proposal::{ACTION_CREATE, STATUS_APPROVED, STATUS_PENDING},
    infrastructure::repositories::{
        number_sequence_repository::SqlxNumberSequenceRepository,
        proposal_repository::SqlxProposalRepository,
    },
    ports::{
        number_sequence_repository::NumberSequenceRepository, proposal_processor::ProposalRegistry,
        proposal_repository::ProposalRepository, testing::FakeProcessor,
    },
};
use uuid::Uuid;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";
const ENTITY: &str = "SYS_TEST";
const PREFIX: &str = "SYS";

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL)
        .await
        .expect("database noto_test harus bisa diakses")
}

async fn reset(pool: &MySqlPool) {
    sqlx::query(
        "DELETE FROM master_data_proposal_items WHERE proposal_id IN \
         (SELECT id FROM master_data_proposals WHERE proposed_by_id IN \
          (SELECT id FROM users WHERE email LIKE 'sys-%'))",
    )
    .execute(pool)
    .await
    .expect("hapus item uji sukses");

    sqlx::query(
        "DELETE FROM master_data_proposals WHERE proposed_by_id IN \
         (SELECT id FROM users WHERE email LIKE 'sys-%')",
    )
    .execute(pool)
    .await
    .expect("hapus proposal uji sukses");

    sqlx::query("DELETE FROM users WHERE email LIKE 'sys-%'")
        .execute(pool)
        .await
        .expect("hapus user uji sukses");

    sqlx::query("DELETE FROM number_sequences WHERE prefix = ?")
        .bind(PREFIX)
        .execute(pool)
        .await
        .expect("hapus nomor urut uji sukses");
}

async fn seed_user(pool: &MySqlPool) -> Uuid {
    let id = Uuid::now_v7();

    sqlx::query(
        "INSERT INTO users (id, email, password_hash, full_name, is_active, role) \
         VALUES (?, ?, 'hash-uji', 'Pengaju Uji', TRUE, 'admin')",
    )
    .bind(id.to_string())
    .bind(format!("sys-{id}@contoh.com"))
    .execute(pool)
    .await
    .expect("insert user uji sukses");

    id
}

fn registry() -> (ProposalRegistry, Arc<FakeProcessor>) {
    let processor = Arc::new(FakeProcessor::default());
    let mut registry = ProposalRegistry::new();
    registry.register(ENTITY, processor.clone());

    (registry, processor)
}

fn command(proposed_by: Uuid, payload: &str) -> SubmitProposalCommand {
    SubmitProposalCommand {
        entity_type: ENTITY.into(),
        action_type: ACTION_CREATE.into(),
        proposed_by_id: proposed_by,
        reason: Some("uji maker-checker".into()),
        items: vec![SubmitItem {
            entity_id: None,
            action_type: None,
            payload_json: payload.into(),
        }],
    }
}

#[tokio::test]
#[serial]
async fn pengajuan_menyimpan_proposal_dan_nomor_urut_di_database() {
    let pool = test_pool().await;
    reset(&pool).await;
    let user = seed_user(&pool).await;

    let proposals = SqlxProposalRepository::new(pool.clone());
    let sequences = SqlxNumberSequenceRepository::new();
    let (registry, _) = registry();

    let mut uow = shared::uow::UnitOfWork::begin(&pool).await.unwrap();
    let pertama = SubmitProposalHandler::new(&proposals, &sequences, &registry)
        .handle(&mut uow, command(user, r#"{"kode":"A"}"#))
        .await
        .expect("pengajuan pertama sukses");
    uow.commit().await.unwrap();

    let mut uow = shared::uow::UnitOfWork::begin(&pool).await.unwrap();
    let kedua = SubmitProposalHandler::new(&proposals, &sequences, &registry)
        .handle(&mut uow, command(user, r#"{"kode":"B"}"#))
        .await
        .expect("pengajuan kedua sukses");
    uow.commit().await.unwrap();

    assert!(pertama.reference_number.starts_with("SYS/"));
    assert!(pertama.reference_number.ends_with("/00001"));
    assert!(kedua.reference_number.ends_with("/00002"));

    let tersimpan = proposals
        .find_by_id(pertama.id)
        .await
        .expect("select proposal sukses")
        .expect("proposal harus ada");
    assert_eq!(tersimpan.status, STATUS_PENDING);
    assert_eq!(tersimpan.proposed_by_id, user);
    assert_eq!(tersimpan.items.len(), 1);
    assert_eq!(tersimpan.items[0].payload_json, r#"{"kode":"A"}"#);
    assert!(tersimpan.items[0].snapshot_json.is_none());

    let mut uow = shared::uow::UnitOfWork::begin(&pool).await.unwrap();
    let nomor = sequences
        .next_number(
            &mut uow,
            PREFIX,
            &system::domain::proposal::period_of(jiff::Timestamp::now()),
        )
        .await
        .expect("nomor urut berikutnya sukses");
    uow.commit().await.unwrap();
    assert_eq!(nomor, 3);

    reset(&pool).await;
}

#[tokio::test]
#[serial]
async fn persetujuan_menjalankan_item_dan_mengubah_status() {
    let pool = test_pool().await;
    reset(&pool).await;
    let user = seed_user(&pool).await;
    let reviewer = seed_user(&pool).await;

    let proposals = SqlxProposalRepository::new(pool.clone());
    let sequences = SqlxNumberSequenceRepository::new();
    let (registry, processor) = registry();

    let mut uow = shared::uow::UnitOfWork::begin(&pool).await.unwrap();
    let proposal = SubmitProposalHandler::new(&proposals, &sequences, &registry)
        .handle(&mut uow, command(user, r#"{"kode":"A"}"#))
        .await
        .expect("pengajuan sukses");
    uow.commit().await.unwrap();

    let disetujui = ApproveProposalHandler::new(&proposals, &registry)
        .handle(ApproveProposalCommand {
            proposal_id: proposal.id,
            reviewed_by_id: reviewer,
        })
        .await
        .expect("persetujuan sukses");

    assert_eq!(disetujui.status, STATUS_APPROVED);
    assert_eq!(disetujui.reviewed_by_id, Some(reviewer));
    assert_eq!(
        processor.calls(),
        vec![r#"CREATE {"kode":"A"}"#.to_string()]
    );

    let tersimpan = proposals
        .find_by_id(proposal.id)
        .await
        .expect("select proposal sukses")
        .expect("proposal harus ada");
    assert_eq!(tersimpan.status, STATUS_APPROVED);
    assert!(tersimpan.reviewed_at.is_some());

    let ulang = ApproveProposalHandler::new(&proposals, &registry)
        .handle(ApproveProposalCommand {
            proposal_id: proposal.id,
            reviewed_by_id: reviewer,
        })
        .await
        .expect_err("persetujuan kedua harus ditolak");
    assert!(matches!(ulang, AppError::Conflict(_)));

    reset(&pool).await;
}

#[tokio::test]
#[serial]
async fn pengaju_tidak_dikenal_ditolak_foreign_key() {
    let pool = test_pool().await;
    reset(&pool).await;

    let proposals = SqlxProposalRepository::new(pool.clone());
    let sequences = SqlxNumberSequenceRepository::new();
    let (registry, _) = registry();

    let mut uow = shared::uow::UnitOfWork::begin(&pool).await.unwrap();
    let err = SubmitProposalHandler::new(&proposals, &sequences, &registry)
        .handle(&mut uow, command(Uuid::now_v7(), r#"{"kode":"A"}"#))
        .await
        .expect_err("pengaju tidak ada harus ditolak");

    assert!(matches!(
        err,
        AppError::Validation(_) | AppError::Internal(_)
    ));

    drop(uow);
    reset(&pool).await;
}
