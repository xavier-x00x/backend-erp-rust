//! Test integrasi repository kategori terhadap MySQL lokal `noto_test`.

use catalog::{
    domain::category::Category,
    infrastructure::repositories::category_repository::SqlxCategoryRepository,
    ports::category_repository::CategoryRepository,
};
use serial_test::serial;
use shared::error::AppError;
use sqlx::MySqlPool;
use uuid::Uuid;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL)
        .await
        .expect("database noto_test harus bisa diakses")
}

async fn reset_categories(pool: &MySqlPool) {
    // Hapus anak terlebih dahulu agar FK self-reference tidak menghalangi.
    sqlx::query("DELETE FROM categories WHERE parent_id IS NOT NULL")
        .execute(pool)
        .await
        .expect("reset anak kategori harus sukses");
    sqlx::query("DELETE FROM categories")
        .execute(pool)
        .await
        .expect("reset tabel categories harus sukses");
}

#[tokio::test]
#[serial]
async fn repository_category_menyimpan_dan_membaca_kembali() {
    let pool = test_pool().await;
    reset_categories(&pool).await;
    let repo = SqlxCategoryRepository::new(pool.clone());

    let induk = Category::new("Elektronik", Some("perangkat elektronik".into()), None, 10)
        .expect("nama valid");
    repo.create(&induk)
        .await
        .expect("insert induk harus sukses");

    let anak = Category::new("Laptop", None, Some(induk.id), 20).expect("nama valid");
    repo.create(&anak).await.expect("insert anak harus sukses");

    let tersimpan = repo
        .find_by_id(anak.id)
        .await
        .expect("select harus sukses")
        .expect("kategori harus ada");
    assert_eq!(tersimpan.name, "Laptop");
    assert_eq!(tersimpan.parent_id, Some(induk.id));
    assert!(tersimpan.is_active);

    let daftar = repo.list(10, 0).await.expect("list harus sukses");
    assert_eq!(daftar.len(), 2);
    assert_eq!(repo.count().await.expect("count harus sukses"), 2);

    repo.set_active(anak.id, false)
        .await
        .expect("update harus sukses");
    let nonaktif = repo
        .find_by_id(anak.id)
        .await
        .expect("select harus sukses")
        .expect("kategori harus ada");
    assert!(!nonaktif.is_active);
}

#[tokio::test]
#[serial]
async fn repository_category_mengembalikan_not_found() {
    let pool = test_pool().await;
    reset_categories(&pool).await;
    let repo = SqlxCategoryRepository::new(pool);

    let err = repo
        .set_active(Uuid::now_v7(), false)
        .await
        .expect_err("ID tidak ada harus 404");

    assert!(matches!(err, AppError::NotFound(_)));
}
