//! Test integrasi pemroses maker-checker produk terhadap `noto_test`.
//!
//! Alur yang diuji: ajukan → setujui untuk `CREATE`, `UPDATE`, dan `DELETE`.

use std::sync::Arc;

use catalog::{
    infrastructure::repositories::product_repository::SqlxProductRepository,
    ports::product_repository::ProductRepository, proposal_processor::CatalogProposalProcessor,
};
use serial_test::serial;
use sqlx::MySqlPool;
use system::{
    cqrs::commands::{
        approve::{ApproveProposalCommand, ApproveProposalHandler},
        submit::{SubmitItem, SubmitProposalCommand, SubmitProposalHandler},
    },
    domain::proposal::{ACTION_CREATE, ACTION_DELETE, ACTION_UPDATE},
    infrastructure::repositories::{
        number_sequence_repository::SqlxNumberSequenceRepository,
        proposal_repository::SqlxProposalRepository,
    },
    ports::{
        proposal_processor::ProposalRegistry,
        proposal_repository::{ProposalFilter, ProposalRepository},
    },
};
use uuid::Uuid;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL)
        .await
        .expect("database noto_test harus bisa diakses")
}

async fn reset(pool: &MySqlPool) {
    sqlx::query(
        "DELETE FROM master_data_proposal_items WHERE proposal_id IN \
         (SELECT id FROM master_data_proposals WHERE proposed_by_id IN \
          (SELECT id FROM users WHERE email LIKE 'mc-%'))",
    )
    .execute(pool)
    .await
    .expect("hapus item uji sukses");

    sqlx::query(
        "DELETE FROM master_data_proposals WHERE proposed_by_id IN \
         (SELECT id FROM users WHERE email LIKE 'mc-%')",
    )
    .execute(pool)
    .await
    .expect("hapus proposal uji sukses");

    sqlx::query("DELETE FROM products WHERE sku LIKE 'MC-%'")
        .execute(pool)
        .await
        .expect("hapus produk uji sukses");

    sqlx::query("DELETE FROM users WHERE email LIKE 'mc-%'")
        .execute(pool)
        .await
        .expect("hapus user uji sukses");
}

async fn seed_user(pool: &MySqlPool) -> Uuid {
    let id = Uuid::now_v7();

    sqlx::query(
        "INSERT INTO users (id, email, password_hash, full_name, is_active, role) \
         VALUES (?, ?, 'hash-uji', 'Pengaju Uji', TRUE, 'admin')",
    )
    .bind(id.to_string())
    .bind(format!("mc-{id}@contoh.com"))
    .execute(pool)
    .await
    .expect("insert user uji sukses");

    id
}

fn registry(pool: &MySqlPool) -> ProposalRegistry {
    let mut registry = ProposalRegistry::new();
    registry.register(
        "PRODUCT",
        Arc::new(CatalogProposalProcessor::new(pool.clone())),
    );

    registry
}

#[tokio::test]
#[serial]
async fn produk_dibuat_diubah_dan_dinonaktifkan_lewat_proposal() {
    let pool = test_pool().await;
    reset(&pool).await;
    let user = seed_user(&pool).await;
    let reviewer = seed_user(&pool).await;

    let products = SqlxProductRepository::new(pool.clone());
    let proposals = SqlxProposalRepository::new(pool.clone());
    let sequences = SqlxNumberSequenceRepository::new();
    let registry = registry(&pool);
    let sku = format!("MC-{}", Uuid::now_v7());

    let mut uow = shared::uow::UnitOfWork::begin(&pool).await.unwrap();
    let buat = SubmitProposalHandler::new(&proposals, &sequences, &registry)
        .handle(
            &mut uow,
            SubmitProposalCommand {
                entity_type: "PRODUCT".into(),
                action_type: ACTION_CREATE.into(),
                proposed_by_id: user,
                reason: Some("tambah produk".into()),
                items: vec![SubmitItem {
                    entity_id: None,
                    action_type: None,
                    payload_json: format!(
                        r#"{{"sku":"{sku}","name":"Produk Uji","price":"12500.50"}}"#
                    ),
                }],
            },
        )
        .await
        .expect("pengajuan produk baru sukses");
    uow.commit().await.unwrap();

    assert!(buat.reference_number.starts_with("PRD/"));

    ApproveProposalHandler::new(&proposals, &registry)
        .handle(ApproveProposalCommand {
            proposal_id: buat.id,
            reviewed_by_id: reviewer,
        })
        .await
        .expect("persetujuan produk baru sukses");

    let produk = products
        .find_by_sku(&sku)
        .await
        .expect("select produk sukses")
        .expect("produk harus dibuat saat proposal disetujui");

    let mut uow = shared::uow::UnitOfWork::begin(&pool).await.unwrap();
    let ubah = SubmitProposalHandler::new(&proposals, &sequences, &registry)
        .handle(&mut uow, SubmitProposalCommand {
            entity_type: "PRODUCT".into(),
            action_type: ACTION_UPDATE.into(),
            proposed_by_id: user,
            reason: Some("ganti nama".into()),
            items: vec![SubmitItem {
                entity_id: Some(produk.id),
                action_type: None,
                payload_json: format!(
                    r#"{{"sku":"{sku}","name":"Nama Baru","price":"13000.00","stock_quantity":0,"is_tracked":true,"is_active":true}}"#
                ),
            }],
        })
        .await
        .expect("pengajuan perubahan sukses");
    uow.commit().await.unwrap();

    assert!(
        ubah.items[0].snapshot_json.is_some(),
        "update harus menyimpan snapshot data lama"
    );

    ApproveProposalHandler::new(&proposals, &registry)
        .handle(ApproveProposalCommand {
            proposal_id: ubah.id,
            reviewed_by_id: reviewer,
        })
        .await
        .expect("persetujuan perubahan sukses");

    let setelah = products
        .find_by_id(produk.id)
        .await
        .expect("select produk sukses")
        .expect("produk harus ada");
    assert_eq!(setelah.name, "Nama Baru");
    assert_eq!(setelah.price.to_string(), "13000.00");

    let mut uow = shared::uow::UnitOfWork::begin(&pool).await.unwrap();
    let hapus = SubmitProposalHandler::new(&proposals, &sequences, &registry)
        .handle(
            &mut uow,
            SubmitProposalCommand {
                entity_type: "PRODUCT".into(),
                action_type: ACTION_DELETE.into(),
                proposed_by_id: user,
                reason: Some("nonaktifkan".into()),
                items: vec![SubmitItem {
                    entity_id: Some(produk.id),
                    action_type: None,
                    payload_json: "{}".into(),
                }],
            },
        )
        .await
        .expect("pengajuan nonaktif sukses");
    uow.commit().await.unwrap();

    ApproveProposalHandler::new(&proposals, &registry)
        .handle(ApproveProposalCommand {
            proposal_id: hapus.id,
            reviewed_by_id: reviewer,
        })
        .await
        .expect("persetujuan nonaktif sukses");

    let nonaktif = products
        .find_by_id(produk.id)
        .await
        .expect("select produk sukses")
        .expect("produk harus ada");
    assert!(!nonaktif.is_active);

    reset(&pool).await;
}

#[tokio::test]
#[serial]
async fn payload_produk_tidak_valid_ditolak_saat_pengajuan() {
    let pool = test_pool().await;
    reset(&pool).await;
    let user = seed_user(&pool).await;

    let proposals = SqlxProposalRepository::new(pool.clone());
    let sequences = SqlxNumberSequenceRepository::new();
    let registry = registry(&pool);

    let mut uow = shared::uow::UnitOfWork::begin(&pool).await.unwrap();
    let err = SubmitProposalHandler::new(&proposals, &sequences, &registry)
        .handle(
            &mut uow,
            SubmitProposalCommand {
                entity_type: "PRODUCT".into(),
                action_type: ACTION_CREATE.into(),
                proposed_by_id: user,
                reason: None,
                items: vec![SubmitItem {
                    entity_id: None,
                    action_type: None,
                    payload_json: r#"{"sku":"MC-RUSAK"}"#.into(),
                }],
            },
        )
        .await
        .expect_err("payload tanpa nama dan harga harus ditolak");

    assert!(matches!(err, shared::error::AppError::Validation(_)));
    assert_eq!(
        proposals
            .count(&ProposalFilter::default())
            .await
            .expect("hitung proposal sukses"),
        0,
        "payload rusak tidak boleh tersimpan"
    );

    drop(uow);
    reset(&pool).await;
}
