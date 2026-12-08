//! Test integrasi repository brand terhadap MySQL lokal `noto_test`
//! (`rules.md` 13.2). Jalankan setelah membuat database test:
//!
//! ```bash
//! mysql -h 127.0.0.1 -P 3306 -u root --skip-password -e \
//!   "CREATE DATABASE IF NOT EXISTS noto_test CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci;"
//! mysql -h 127.0.0.1 -P 3306 -u root --skip-password noto_test < migrations/0001_create_tables.sql
//! ```

use catalog::{
    domain::brand::Brand, infrastructure::repositories::brand_repository::SqlxBrandRepository,
    ports::brand_repository::BrandRepository,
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

async fn reset_brands(pool: &MySqlPool) {
    sqlx::query("DELETE FROM brands")
        .execute(pool)
        .await
        .expect("reset tabel brands harus sukses");
}

#[tokio::test]
#[serial]
async fn repository_brand_menyimpan_dan_membaca_kembali() {
    let pool = test_pool().await;
    reset_brands(&pool).await;
    let repo = SqlxBrandRepository::new(pool.clone());

    let brand = Brand::new("Kopi Nusantara", Some("biji kopi lokal".into())).expect("nama valid");
    repo.create(&brand).await.expect("insert harus sukses");

    let tersimpan = repo
        .find_by_id(brand.id)
        .await
        .expect("select harus sukses")
        .expect("brand harus ada");
    assert_eq!(tersimpan.name, "Kopi Nusantara");
    assert!(tersimpan.is_active);

    let daftar = repo.list(10, 0).await.expect("list harus sukses");
    assert_eq!(daftar.len(), 1);
    assert_eq!(repo.count().await.expect("count harus sukses"), 1);

    repo.set_active(brand.id, false)
        .await
        .expect("update harus sukses");
    let nonaktif = repo
        .find_by_id(brand.id)
        .await
        .expect("select harus sukses")
        .expect("brand harus ada");
    assert!(!nonaktif.is_active);
}

#[tokio::test]
#[serial]
async fn repository_brand_menolak_nama_duplikat() {
    let pool = test_pool().await;
    reset_brands(&pool).await;
    let repo = SqlxBrandRepository::new(pool);

    let pertama = Brand::new("Kopi Nusantara", None).expect("nama valid");
    repo.create(&pertama).await.expect("insert pertama sukses");

    let kedua = Brand::new("kopi nusantara", None).expect("nama valid");
    let err = repo
        .create(&kedua)
        .await
        .expect_err("nama sama harus ditolak unique index");

    assert!(matches!(err, AppError::Conflict(_)));
    assert!(
        repo.find_by_name("  KOPI NUSANTARA ")
            .await
            .expect("select sukses")
            .is_some()
    );
}

#[tokio::test]
#[serial]
async fn repository_brand_mengembalikan_not_found() {
    let pool = test_pool().await;
    reset_brands(&pool).await;
    let repo = SqlxBrandRepository::new(pool);

    let err = repo
        .set_active(uuid::Uuid::now_v7(), false)
        .await
        .expect_err("ID tidak ada harus 404");

    assert!(matches!(err, AppError::NotFound(_)));
}
