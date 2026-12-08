//! Test integrasi repository pajak terhadap MySQL lokal `noto_test`.

use bigdecimal::BigDecimal;
use catalog::{
    domain::tax::Tax, infrastructure::repositories::tax_repository::SqlxTaxRepository,
    ports::tax_repository::TaxRepository,
};
use serial_test::serial;
use shared::error::AppError;
use sqlx::MySqlPool;
use std::str::FromStr;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL)
        .await
        .expect("database noto_test harus bisa diakses")
}

async fn reset_taxes(pool: &MySqlPool) {
    sqlx::query("DELETE FROM taxes")
        .execute(pool)
        .await
        .expect("reset tabel taxes harus sukses");
}

#[tokio::test]
#[serial]
async fn repository_tax_menyimpan_dan_membaca_kembali() {
    let pool = test_pool().await;
    reset_taxes(&pool).await;
    let repo = SqlxTaxRepository::new(pool.clone());

    let tax = Tax::new(
        "PPN",
        "Pajak Pertambahan Nilai",
        BigDecimal::from_str("11.00").expect("desimal valid"),
    )
    .expect("data valid");
    repo.create(&tax).await.expect("insert harus sukses");

    let tersimpan = repo
        .find_by_id(tax.id)
        .await
        .expect("select harus sukses")
        .expect("pajak harus ada");
    assert_eq!(tersimpan.code, "PPN");
    assert!(tersimpan.is_active);

    let daftar = repo.list(10, 0).await.expect("list harus sukses");
    assert_eq!(daftar.len(), 1);
    assert_eq!(repo.count().await.expect("count harus sukses"), 1);

    repo.set_active(tax.id, false)
        .await
        .expect("update harus sukses");
    let nonaktif = repo
        .find_by_id(tax.id)
        .await
        .expect("select harus sukses")
        .expect("pajak harus ada");
    assert!(!nonaktif.is_active);
}

#[tokio::test]
#[serial]
async fn repository_tax_menolak_kode_duplikat() {
    let pool = test_pool().await;
    reset_taxes(&pool).await;
    let repo = SqlxTaxRepository::new(pool);

    let pertama = Tax::new("PPN", "Pajak 1", BigDecimal::from(10)).expect("data valid");
    repo.create(&pertama).await.expect("insert pertama sukses");

    let kedua = Tax::new("ppn", "Pajak 2", BigDecimal::from(12)).expect("data valid");
    let err = repo
        .create(&kedua)
        .await
        .expect_err("kode sama harus ditolak unique index");

    assert!(matches!(err, AppError::Conflict(_)));
}
