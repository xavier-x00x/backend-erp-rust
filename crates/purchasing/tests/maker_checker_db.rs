//! Test integrasi pemroses maker-checker supplier terhadap `noto_test`.
//!
//! Alur yang diuji: ajukan → setujui untuk `CREATE`, `UPDATE`, dan `DELETE` pada
//! `SUPPLIER` dan `PRODUCT_SUPPLIER`, plus penolakan payload rusak.

use std::sync::Arc;

use purchasing::{
    domain::supplier::Supplier,
    infrastructure::repositories::{
        product_supplier_repository::SqlxProductSupplierRepository,
        supplier_repository::SqlxSupplierRepository,
    },
    ports::{
        product_supplier_repository::ProductSupplierRepository,
        supplier_repository::SupplierRepository,
    },
    proposal_processor::{ProductSupplierProposalProcessor, SupplierProposalProcessor},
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

/// Menghapus data uji berprefix `mcs-`.
async fn reset(pool: &MySqlPool) {
    sqlx::query(
        "DELETE FROM master_data_proposal_items WHERE proposal_id IN \
         (SELECT id FROM master_data_proposals WHERE proposed_by_id IN \
          (SELECT id FROM users WHERE email LIKE 'mcs-%'))",
    )
    .execute(pool)
    .await
    .expect("hapus item uji sukses");

    sqlx::query(
        "DELETE FROM master_data_proposals WHERE proposed_by_id IN \
         (SELECT id FROM users WHERE email LIKE 'mcs-%')",
    )
    .execute(pool)
    .await
    .expect("hapus proposal uji sukses");

    sqlx::query(
        "DELETE FROM product_suppliers WHERE product_id IN \
         (SELECT id FROM products WHERE sku LIKE 'MCS-%')",
    )
    .execute(pool)
    .await
    .expect("hapus produk-supplier uji sukses");

    sqlx::query("DELETE FROM products WHERE sku LIKE 'MCS-%'")
        .execute(pool)
        .await
        .expect("hapus produk uji sukses");

    sqlx::query("DELETE FROM suppliers WHERE code LIKE 'MCS-%'")
        .execute(pool)
        .await
        .expect("hapus supplier uji sukses");

    sqlx::query("DELETE FROM users WHERE email LIKE 'mcs-%'")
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
    .bind(format!("mcs-{id}@contoh.com"))
    .execute(pool)
    .await
    .expect("insert user uji sukses");

    id
}

/// Membuat produk dan supplier langsung di database untuk uji hubungannya.
async fn seed_product_and_supplier(pool: &MySqlPool) -> (Uuid, Uuid) {
    let product = Uuid::now_v7();
    let supplier = Uuid::now_v7();

    sqlx::query(
        "INSERT INTO products (id, sku, name, price, stock_quantity, is_active, is_tracked) \
         VALUES (?, ?, 'Produk Uji Hubungan', 1000.00, 0, TRUE, TRUE)",
    )
    .bind(product.to_string())
    .bind(format!("MCS-{product}"))
    .execute(pool)
    .await
    .expect("insert produk uji sukses");

    sqlx::query(
        "INSERT INTO suppliers (id, code, name, is_active) VALUES (?, ?, 'PT Uji Hubungan', TRUE)",
    )
    .bind(supplier.to_string())
    .bind(format!("MCS-{supplier}"))
    .execute(pool)
    .await
    .expect("insert supplier uji sukses");

    (product, supplier)
}

fn registry(pool: &MySqlPool) -> ProposalRegistry {
    let mut registry = ProposalRegistry::new();
    registry.register(
        "SUPPLIER",
        Arc::new(SupplierProposalProcessor::new(pool.clone())),
    );
    registry.register(
        "PRODUCT_SUPPLIER",
        Arc::new(ProductSupplierProposalProcessor::new(pool.clone())),
    );

    registry
}

#[tokio::test]
#[serial]
async fn supplier_dibuat_lewat_proposal() {
    let pool = test_pool().await;
    reset(&pool).await;
    let user = seed_user(&pool).await;
    let reviewer = seed_user(&pool).await;
    let kode = format!("MCS-{}", Uuid::now_v7());

    let suppliers = SqlxSupplierRepository::new(pool.clone());
    let proposals = SqlxProposalRepository::new(pool.clone());
    let sequences = SqlxNumberSequenceRepository::new();
    let registry = registry(&pool);

    let mut uow = shared::uow::UnitOfWork::begin(&pool).await.unwrap();
    let buat = SubmitProposalHandler::new(&proposals, &sequences, &registry)
        .handle(&mut uow, SubmitProposalCommand {
            entity_type: "SUPPLIER".into(),
            action_type: ACTION_CREATE.into(),
            proposed_by_id: user,
            reason: Some("tambah supplier".into()),
            items: vec![SubmitItem {
                entity_id: None,
                action_type: None,
                payload_json: format!(
                    r#"{{"code":"  {kode}  ","name":"  PT Uji Sumber  ","email":"uji@sumber.test"}}"#
                ),
            }],
        })
        .await
        .expect("pengajuan supplier baru sukses");
    uow.commit().await.unwrap();

    assert!(buat.reference_number.starts_with("SUP/"));

    ApproveProposalHandler::new(&proposals, &registry)
        .handle(ApproveProposalCommand {
            proposal_id: buat.id,
            reviewed_by_id: reviewer,
        })
        .await
        .expect("persetujuan supplier baru sukses");

    let supplier = suppliers
        .list(50, 0)
        .await
        .expect("select supplier sukses")
        .into_iter()
        .find(|item| item.code == kode)
        .expect("supplier harus dibuat saat proposal disetujui");

    assert_eq!(supplier.name, "PT Uji Sumber");
    assert_eq!(supplier.email.as_deref(), Some("uji@sumber.test"));
    assert!(supplier.is_active);

    reset(&pool).await;
}

#[tokio::test]
#[serial]
async fn supplier_diubah_dan_dinonaktifkan_lewat_proposal() {
    let pool = test_pool().await;
    reset(&pool).await;
    let user = seed_user(&pool).await;
    let reviewer = seed_user(&pool).await;
    let kode = format!("MCS-{}", Uuid::now_v7());

    let suppliers = SqlxSupplierRepository::new(pool.clone());
    let awal = Supplier::new(
        kode.clone(),
        "PT Nama Lama",
        None,
        Some("lama@sumber.test".into()),
        None,
        None,
    )
    .expect("data valid");
    suppliers.create(&awal).await.expect("seed supplier sukses");

    let proposals = SqlxProposalRepository::new(pool.clone());
    let sequences = SqlxNumberSequenceRepository::new();
    let registry = registry(&pool);

    let mut uow = shared::uow::UnitOfWork::begin(&pool).await.unwrap();
    let ubah = SubmitProposalHandler::new(&proposals, &sequences, &registry)
        .handle(&mut uow, SubmitProposalCommand {
            entity_type: "SUPPLIER".into(),
            action_type: ACTION_UPDATE.into(),
            proposed_by_id: user,
            reason: Some("ganti nama".into()),
            items: vec![SubmitItem {
                entity_id: Some(awal.id),
                action_type: None,
                payload_json: format!(
                    r#"{{"code":"{kode}","name":"PT Nama Baru","phone":"021-777","is_active":true}}"#
                ),
            }],
        })
        .await
        .expect("pengajuan ubah supplier sukses");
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
        .expect("persetujuan ubah supplier sukses");

    let setelah = suppliers
        .find_by_id(awal.id)
        .await
        .expect("select supplier sukses")
        .expect("supplier harus ada");
    assert_eq!(setelah.name, "PT Nama Baru");
    assert_eq!(setelah.phone.as_deref(), Some("021-777"));
    assert_eq!(
        setelah.email.as_deref(),
        Some("lama@sumber.test"),
        "field yang tidak dikirim harus memakai nilai lama"
    );
    assert_eq!(setelah.code, kode, "kode lama tetap dipakai");

    let mut uow = shared::uow::UnitOfWork::begin(&pool).await.unwrap();
    let hapus = SubmitProposalHandler::new(&proposals, &sequences, &registry)
        .handle(
            &mut uow,
            SubmitProposalCommand {
                entity_type: "SUPPLIER".into(),
                action_type: ACTION_DELETE.into(),
                proposed_by_id: user,
                reason: Some("nonaktifkan".into()),
                items: vec![SubmitItem {
                    entity_id: Some(awal.id),
                    action_type: None,
                    payload_json: "{}".into(),
                }],
            },
        )
        .await
        .expect("pengajuan nonaktif supplier sukses");
    uow.commit().await.unwrap();

    ApproveProposalHandler::new(&proposals, &registry)
        .handle(ApproveProposalCommand {
            proposal_id: hapus.id,
            reviewed_by_id: reviewer,
        })
        .await
        .expect("persetujuan nonaktif supplier sukses");

    let nonaktif = suppliers
        .find_by_id(awal.id)
        .await
        .expect("select supplier sukses")
        .expect("supplier harus ada");
    assert!(!nonaktif.is_active);

    reset(&pool).await;
}

#[tokio::test]
#[serial]
async fn produk_supplier_dibuat_diubah_dan_dinonaktifkan_lewat_proposal() {
    let pool = test_pool().await;
    reset(&pool).await;
    let user = seed_user(&pool).await;
    let reviewer = seed_user(&pool).await;
    let (product, supplier) = seed_product_and_supplier(&pool).await;

    let items = SqlxProductSupplierRepository::new(pool.clone());
    let proposals = SqlxProposalRepository::new(pool.clone());
    let sequences = SqlxNumberSequenceRepository::new();
    let registry = registry(&pool);

    let mut uow = shared::uow::UnitOfWork::begin(&pool).await.unwrap();
    let buat = SubmitProposalHandler::new(&proposals, &sequences, &registry)
        .handle(&mut uow, SubmitProposalCommand {
            entity_type: "PRODUCT_SUPPLIER".into(),
            action_type: ACTION_CREATE.into(),
            proposed_by_id: user,
            reason: Some("hubungkan produk dan supplier".into()),
            items: vec![SubmitItem {
                entity_id: None,
                action_type: None,
                payload_json: format!(
                    r#"{{"product_id":"{product}","supplier_id":"{supplier}","lead_time_days":5,"min_order_quantity":10,"preferred_price":"15000.00"}}"#
                ),
            }],
        })
        .await
        .expect("pengajuan hubungan baru sukses");
    uow.commit().await.unwrap();

    assert!(buat.reference_number.starts_with("PSP/"));

    ApproveProposalHandler::new(&proposals, &registry)
        .handle(ApproveProposalCommand {
            proposal_id: buat.id,
            reviewed_by_id: reviewer,
        })
        .await
        .expect("persetujuan hubungan baru sukses");

    let hubungan = items
        .list(Some(product), 10, 0)
        .await
        .expect("select hubungan sukses");
    assert_eq!(hubungan.len(), 1, "satu hubungan harus dibuat");
    assert_eq!(hubungan[0].lead_time_days, 5);
    let hubungan_id = hubungan[0].id;

    let mut uow = shared::uow::UnitOfWork::begin(&pool).await.unwrap();
    let ubah = SubmitProposalHandler::new(&proposals, &sequences, &registry)
        .handle(&mut uow, SubmitProposalCommand {
            entity_type: "PRODUCT_SUPPLIER".into(),
            action_type: ACTION_UPDATE.into(),
            proposed_by_id: user,
            reason: Some("ubah lead time".into()),
            items: vec![SubmitItem {
                entity_id: Some(hubungan_id),
                action_type: None,
                payload_json: format!(
                    r#"{{"product_id":"{product}","supplier_id":"{supplier}","lead_time_days":9,"min_order_quantity":20,"preferred_price":"16000.00","is_active":true}}"#
                ),
            }],
        })
        .await
        .expect("pengajuan ubah hubungan sukses");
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
        .expect("persetujuan ubah hubungan sukses");

    let setelah = items
        .find_by_id(hubungan_id)
        .await
        .expect("select hubungan sukses")
        .expect("hubungan harus ada");
    assert_eq!(setelah.lead_time_days, 9);
    assert_eq!(setelah.min_order_quantity, 20);
    assert_eq!(
        setelah
            .preferred_price
            .as_ref()
            .expect("harga preferensi harus terisi")
            .to_string(),
        "16000.00"
    );

    // ubah sebagian: min order dan harga tidak dikirim, nilainya harus tetap
    let mut uow = shared::uow::UnitOfWork::begin(&pool).await.unwrap();
    let ubah_sebagian = SubmitProposalHandler::new(&proposals, &sequences, &registry)
        .handle(
            &mut uow,
            SubmitProposalCommand {
                entity_type: "PRODUCT_SUPPLIER".into(),
                action_type: ACTION_UPDATE.into(),
                proposed_by_id: user,
                reason: Some("ubah lead time saja".into()),
                items: vec![SubmitItem {
                    entity_id: Some(hubungan_id),
                    action_type: None,
                    payload_json: r#"{"lead_time_days":11}"#.into(),
                }],
            },
        )
        .await
        .expect("pengajuan ubah sebagian sukses");
    uow.commit().await.unwrap();

    ApproveProposalHandler::new(&proposals, &registry)
        .handle(ApproveProposalCommand {
            proposal_id: ubah_sebagian.id,
            reviewed_by_id: reviewer,
        })
        .await
        .expect("persetujuan ubah sebagian sukses");

    let sebagian = items
        .find_by_id(hubungan_id)
        .await
        .expect("select hubungan sukses")
        .expect("hubungan harus ada");
    assert_eq!(sebagian.lead_time_days, 11);
    assert_eq!(
        sebagian.min_order_quantity, 20,
        "min order yang tidak dikirim harus memakai nilai lama"
    );
    assert_eq!(
        sebagian
            .preferred_price
            .as_ref()
            .expect("harga preferensi harus tetap terisi")
            .to_string(),
        "16000.00",
        "harga yang tidak dikirim harus memakai nilai lama"
    );
    assert_eq!(sebagian.product_id, product);
    assert_eq!(sebagian.supplier_id, supplier);

    let mut uow = shared::uow::UnitOfWork::begin(&pool).await.unwrap();
    let hapus = SubmitProposalHandler::new(&proposals, &sequences, &registry)
        .handle(
            &mut uow,
            SubmitProposalCommand {
                entity_type: "PRODUCT_SUPPLIER".into(),
                action_type: ACTION_DELETE.into(),
                proposed_by_id: user,
                reason: Some("nonaktifkan hubungan".into()),
                items: vec![SubmitItem {
                    entity_id: Some(hubungan_id),
                    action_type: None,
                    payload_json: "{}".into(),
                }],
            },
        )
        .await
        .expect("pengajuan nonaktif hubungan sukses");
    uow.commit().await.unwrap();

    ApproveProposalHandler::new(&proposals, &registry)
        .handle(ApproveProposalCommand {
            proposal_id: hapus.id,
            reviewed_by_id: reviewer,
        })
        .await
        .expect("persetujuan nonaktif hubungan sukses");

    let nonaktif = items
        .find_by_id(hubungan_id)
        .await
        .expect("select hubungan sukses")
        .expect("hubungan harus ada");
    assert!(!nonaktif.is_active);

    reset(&pool).await;
}

#[tokio::test]
#[serial]
async fn payload_supplier_rusak_ditolak_saat_pengajuan() {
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
                entity_type: "SUPPLIER".into(),
                action_type: ACTION_CREATE.into(),
                proposed_by_id: user,
                reason: None,
                items: vec![SubmitItem {
                    entity_id: None,
                    action_type: None,
                    payload_json: r#"{"code":"MCS-X"}"#.into(),
                }],
            },
        )
        .await
        .expect_err("payload tanpa nama harus ditolak");

    assert!(matches!(err, shared::error::AppError::Validation(_)));

    drop(uow);
    reset(&pool).await;
}
