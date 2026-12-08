//! Test integrasi repository satuan terhadap MySQL lokal `noto_test`.

use catalog::{
    domain::uom::Uom, infrastructure::repositories::uom_repository::SqlxUomRepository,
    ports::uom_repository::UomRepository,
};
use serial_test::serial;
use shared::error::AppError;
use sqlx::MySqlPool;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL)
        .await
        .expect("database noto_test harus bisa diakses")
}

async fn reset_uoms(pool: &MySqlPool) {
    sqlx::query("DELETE FROM uoms")
        .execute(pool)
        .await
        .expect("reset tabel uoms harus sukses");
}

#[tokio::test]
#[serial]
async fn repository_uom_menyimpan_dan_membaca_kembali() {
    let pool = test_pool().await;
    reset_uoms(&pool).await;
    let repo = SqlxUomRepository::new(pool.clone());

    let uom = Uom::new("PCS", "Pieces", Some("pcs".into())).expect("data valid");
    repo.create(&uom).await.expect("insert harus sukses");

    let tersimpan = repo
        .find_by_id(uom.id)
        .await
        .expect("select harus sukses")
        .expect("satuan harus ada");
    assert_eq!(tersimpan.code, "PCS");
    assert!(tersimpan.is_active);

    let daftar = repo.list(10, 0).await.expect("list harus sukses");
    assert_eq!(daftar.len(), 1);
    assert_eq!(repo.count().await.expect("count harus sukses"), 1);

    repo.set_active(uom.id, false)
        .await
        .expect("update harus sukses");
    let nonaktif = repo
        .find_by_id(uom.id)
        .await
        .expect("select harus sukses")
        .expect("satuan harus ada");
    assert!(!nonaktif.is_active);
}

#[tokio::test]
#[serial]
async fn repository_uom_menolak_kode_duplikat() {
    let pool = test_pool().await;
    reset_uoms(&pool).await;
    let repo = SqlxUomRepository::new(pool);

    let pertama = Uom::new("PCS", "Pieces", None).expect("data valid");
    repo.create(&pertama).await.expect("insert pertama sukses");

    let kedua = Uom::new("pcs", "Pieces 2", None).expect("data valid");
    let err = repo
        .create(&kedua)
        .await
        .expect_err("kode sama harus ditolak unique index");

    assert!(matches!(err, AppError::Conflict(_)));
}
