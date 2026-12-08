//! Test integrasi repository item harga terhadap MySQL lokal `noto_test`.

use bigdecimal::BigDecimal;
use catalog::{
    domain::price_list::PriceList, domain::price_list_item::PriceListItem,
    domain::product::Product,
    infrastructure::repositories::price_list_item_repository::SqlxPriceListItemRepository,
    infrastructure::repositories::price_list_repository::SqlxPriceListRepository,
    infrastructure::repositories::product_repository::SqlxProductRepository,
    ports::price_list_item_repository::PriceListItemRepository,
    ports::price_list_repository::PriceListRepository,
    ports::product_repository::ProductRepository,
};
use serial_test::serial;
use sqlx::MySqlPool;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL)
        .await
        .expect("database noto_test harus bisa diakses")
}

async fn reset_all(pool: &MySqlPool) {
    sqlx::query("DELETE FROM price_list_items")
        .execute(pool)
        .await
        .expect("reset tabel price_list_items harus sukses");
    sqlx::query("DELETE FROM price_lists")
        .execute(pool)
        .await
        .expect("reset tabel price_lists harus sukses");
    sqlx::query("DELETE FROM products")
        .execute(pool)
        .await
        .expect("reset tabel products harus sukses");
}

#[tokio::test]
#[serial]
async fn repository_price_list_item_menyimpan_dan_menghapus() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let product_repo = SqlxProductRepository::new(pool.clone());
    let product = Product::new(
        "SKU-PLI",
        "Produk PLI",
        None,
        None,
        None,
        BigDecimal::from(10),
        None,
        0,
        true,
    )
    .expect("data valid");
    product_repo
        .create(&product)
        .await
        .expect("insert produk harus sukses");

    let price_list_repo = SqlxPriceListRepository::new(pool.clone());
    let price_list = PriceList::new("Harga", None, None, None).expect("data valid");
    price_list_repo
        .create(&price_list)
        .await
        .expect("insert daftar harga harus sukses");

    let item_repo = SqlxPriceListItemRepository::new(pool.clone());
    let item = PriceListItem::new(price_list.id, product.id, BigDecimal::from(9), None, None)
        .expect("data valid");
    item_repo
        .create(&item)
        .await
        .expect("insert item harus sukses");

    let tersimpan = item_repo
        .find_by_id(item.id)
        .await
        .expect("select harus sukses")
        .expect("item harus ada");
    assert_eq!(tersimpan.price_list_id, price_list.id);

    let daftar = item_repo
        .list(Some(price_list.id), None, 10, 0)
        .await
        .expect("list harus sukses");
    assert_eq!(daftar.len(), 1);
    assert_eq!(
        item_repo
            .count(Some(price_list.id), None)
            .await
            .expect("count harus sukses"),
        1
    );

    item_repo.delete(item.id).await.expect("hapus harus sukses");
    assert!(
        item_repo
            .find_by_id(item.id)
            .await
            .expect("select harus sukses")
            .is_none()
    );
}
