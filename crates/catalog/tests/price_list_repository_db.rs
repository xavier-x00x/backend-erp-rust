//! Test integrasi repository daftar harga terhadap MySQL lokal `noto_test`.

use catalog::{
    domain::price_list::PriceList,
    infrastructure::repositories::price_list_repository::SqlxPriceListRepository,
    ports::price_list_repository::PriceListRepository,
};
use serial_test::serial;
use sqlx::MySqlPool;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL)
        .await
        .expect("database noto_test harus bisa diakses")
}

async fn reset_price_lists(pool: &MySqlPool) {
    sqlx::query("DELETE FROM price_list_items")
        .execute(pool)
        .await
        .expect("reset tabel price_list_items harus sukses");
    sqlx::query("DELETE FROM price_lists")
        .execute(pool)
        .await
        .expect("reset tabel price_lists harus sukses");
}

#[tokio::test]
#[serial]
async fn repository_price_list_menyimpan_dan_membaca_kembali() {
    let pool = test_pool().await;
    reset_price_lists(&pool).await;
    let repo = SqlxPriceListRepository::new(pool.clone());

    let price_list = PriceList::new("Harga Grosir", Some("deskripsi".into()), None, None)
        .expect("data valid");
    repo.create(&price_list).await.expect("insert harus sukses");

    let tersimpan = repo
        .find_by_id(price_list.id)
        .await
        .expect("select harus sukses")
        .expect("daftar harga harus ada");
    assert_eq!(tersimpan.name, "Harga Grosir");
    assert!(tersimpan.is_active);

    let daftar = repo.list(None, 10, 0).await.expect("list harus sukses");
    assert_eq!(daftar.len(), 1);
    assert_eq!(repo.count(None).await.expect("count harus sukses"), 1);

    repo.set_active(price_list.id, false)
        .await
        .expect("update harus sukses");
    let nonaktif = repo
        .find_by_id(price_list.id)
        .await
        .expect("select harus sukses")
        .expect("daftar harga harus ada");
    assert!(!nonaktif.is_active);
}
