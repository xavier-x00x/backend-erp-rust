//! Test integrasi pemroses maker-checker harga produk terhadap `noto_test`.
//!
//! Alur yang diuji: ajukan → setujui untuk `CREATE`, `UPDATE`, dan `DELETE`.

use std::sync::Arc;

use catalog::{
    infrastructure::repositories::product_price_repository::SqlxProductPriceRepository,
    ports::product_price_repository::ProductPriceRepository,
    proposal_processor::ProductPriceProposalProcessor,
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
    ports::proposal_processor::ProposalRegistry,
};
use uuid::Uuid;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL)
        .await
        .expect("database noto_test harus bisa diakses")
}

/// Menghapus data uji berprefix `mpp-`.
async fn reset(pool: &MySqlPool) {
    sqlx::query(
        "DELETE FROM master_data_proposal_items WHERE proposal_id IN \
         (SELECT id FROM master_data_proposals WHERE proposed_by_id IN \
          (SELECT id FROM users WHERE email LIKE 'mpp-%'))",
    )
    .execute(pool)
    .await
    .expect("hapus item uji sukses");

    sqlx::query(
        "DELETE FROM master_data_proposals WHERE proposed_by_id IN \
         (SELECT id FROM users WHERE email LIKE 'mpp-%')",
    )
    .execute(pool)
    .await
    .expect("hapus proposal uji sukses");

    sqlx::query(
        "DELETE FROM product_prices WHERE product_id IN (SELECT id FROM products WHERE sku LIKE 'MPP-%')",
    )
    .execute(pool)
    .await
    .expect("hapus harga produk uji sukses");

    sqlx::query("DELETE FROM products WHERE sku LIKE 'MPP-%'")
        .execute(pool)
        .await
        .expect("hapus produk uji sukses");

    sqlx::query("DELETE FROM price_lists WHERE name LIKE 'MPP-%'")
        .execute(pool)
        .await
        .expect("hapus daftar harga uji sukses");

    sqlx::query("DELETE FROM uoms WHERE code LIKE 'MPP-%'")
        .execute(pool)
        .await
        .expect("hapus satuan uji sukses");

    sqlx::query("DELETE FROM users WHERE email LIKE 'mpp-%'")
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
    .bind(format!("mpp-{id}@contoh.com"))
    .execute(pool)
    .await
    .expect("insert user uji sukses");

    id
}

/// Menyiapkan daftar harga, produk, dan satuan yang dibutuhkan foreign key.
async fn seed_refs(pool: &MySqlPool) -> (Uuid, Uuid, Uuid) {
    let price_list = Uuid::now_v7();
    let product = Uuid::now_v7();
    let uom = Uuid::now_v7();

    sqlx::query("INSERT INTO price_lists (id, name, is_active) VALUES (?, ?, TRUE)")
        .bind(price_list.to_string())
        .bind(format!("MPP-{price_list}"))
        .execute(pool)
        .await
        .expect("insert daftar harga uji sukses");

    sqlx::query(
        "INSERT INTO products (id, sku, name, price, stock_quantity, is_active, is_tracked) \
         VALUES (?, ?, 'Produk Harga Uji', 1000.00, 0, TRUE, TRUE)",
    )
    .bind(product.to_string())
    .bind(format!("MPP-{product}"))
    .execute(pool)
    .await
    .expect("insert produk uji sukses");

    sqlx::query("INSERT INTO uoms (id, code, name, is_active) VALUES (?, ?, 'Satuan Uji', TRUE)")
        .bind(uom.to_string())
        .bind(format!("MPP-{}", &uom.to_string()[..8]))
        .execute(pool)
        .await
        .expect("insert satuan uji sukses");

    (price_list, product, uom)
}

fn registry(pool: &MySqlPool) -> ProposalRegistry {
    let mut registry = ProposalRegistry::new();
    registry.register(
        "PRODUCT_PRICE",
        Arc::new(ProductPriceProposalProcessor::new(pool.clone())),
    );

    registry
}

#[tokio::test]
#[serial]
async fn harga_produk_dibuat_diubah_dan_dihapus_lewat_proposal() {
    let pool = test_pool().await;
    reset(&pool).await;
    let user = seed_user(&pool).await;
    let reviewer = seed_user(&pool).await;
    let (price_list, product, uom) = seed_refs(&pool).await;

    let prices = SqlxProductPriceRepository::new(pool.clone());
    let proposals = SqlxProposalRepository::new(pool.clone());
    let sequences = SqlxNumberSequenceRepository::new();
    let registry = registry(&pool);

    let mut uow = shared::uow::UnitOfWork::begin(&pool).await.unwrap();
    let buat = SubmitProposalHandler::new(&proposals, &sequences, &registry)
        .handle(&mut uow, SubmitProposalCommand {
            entity_type: "PRODUCT_PRICE".into(),
            action_type: ACTION_CREATE.into(),
            proposed_by_id: user,
            reason: Some("tambah harga".into()),
            items: vec![SubmitItem {
                entity_id: None,
                action_type: None,
                payload_json: format!(
                    r#"{{"price_list_id":"{price_list}","product_id":"{product}","uom_id":"{uom}","markup_pct":"10","sell_price":"12500.50"}}"#
                ),
            }],
        })
        .await
        .expect("pengajuan harga baru sukses");
    uow.commit().await.unwrap();

    assert!(buat.reference_number.starts_with("PRC/"));

    ApproveProposalHandler::new(&proposals, &registry)
        .handle(ApproveProposalCommand {
            proposal_id: buat.id,
            reviewed_by_id: reviewer,
        })
        .await
        .expect("persetujuan harga baru sukses");

    let harga = prices
        .list(None, Some(product), None, 10, 0)
        .await
        .expect("select harga sukses");
    assert_eq!(harga.len(), 1, "satu harga harus dibuat");
    assert_eq!(harga[0].sell_price.to_string(), "12500.50");
    let harga_id = harga[0].id;

    let mut uow = shared::uow::UnitOfWork::begin(&pool).await.unwrap();
    let ubah = SubmitProposalHandler::new(&proposals, &sequences, &registry)
        .handle(&mut uow, SubmitProposalCommand {
            entity_type: "PRODUCT_PRICE".into(),
            action_type: ACTION_UPDATE.into(),
            proposed_by_id: user,
            reason: Some("naikkan harga".into()),
            items: vec![SubmitItem {
                entity_id: Some(harga_id),
                action_type: None,
                payload_json: format!(
                    r#"{{"price_list_id":"{price_list}","product_id":"{product}","uom_id":"{uom}","markup_pct":"15","sell_price":"13000.00"}}"#
                ),
            }],
        })
        .await
        .expect("pengajuan perubahan harga sukses");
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
        .expect("persetujuan perubahan harga sukses");

    let setelah = prices
        .find_by_id(harga_id)
        .await
        .expect("select harga sukses")
        .expect("harga harus ada");
    assert_eq!(setelah.sell_price.to_string(), "13000.00");
    assert_eq!(setelah.markup_pct.to_string(), "15.00");

    let mut uow = shared::uow::UnitOfWork::begin(&pool).await.unwrap();
    let hapus = SubmitProposalHandler::new(&proposals, &sequences, &registry)
        .handle(
            &mut uow,
            SubmitProposalCommand {
                entity_type: "PRODUCT_PRICE".into(),
                action_type: ACTION_DELETE.into(),
                proposed_by_id: user,
                reason: Some("hapus harga".into()),
                items: vec![SubmitItem {
                    entity_id: Some(harga_id),
                    action_type: None,
                    payload_json: "{}".into(),
                }],
            },
        )
        .await
        .expect("pengajuan hapus harga sukses");
    uow.commit().await.unwrap();

    ApproveProposalHandler::new(&proposals, &registry)
        .handle(ApproveProposalCommand {
            proposal_id: hapus.id,
            reviewed_by_id: reviewer,
        })
        .await
        .expect("persetujuan hapus harga sukses");

    assert!(
        prices
            .find_by_id(harga_id)
            .await
            .expect("select harga sukses")
            .is_none(),
        "harga harus terhapus"
    );

    reset(&pool).await;
}

#[tokio::test]
#[serial]
async fn payload_harga_produk_tidak_valid_ditolak_saat_pengajuan() {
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
                entity_type: "PRODUCT_PRICE".into(),
                action_type: ACTION_CREATE.into(),
                proposed_by_id: user,
                reason: None,
                items: vec![SubmitItem {
                    entity_id: None,
                    action_type: None,
                    payload_json: r#"{"sell_price":""}"#.into(),
                }],
            },
        )
        .await
        .expect_err("payload tanpa harga jual harus ditolak");

    assert!(matches!(err, shared::error::AppError::Validation(_)));

    drop(uow);
    reset(&pool).await;
}
