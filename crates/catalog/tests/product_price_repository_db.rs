//! Test integrasi repository harga produk terhadap MySQL lokal `noto_test`.

use bigdecimal::BigDecimal;
use catalog::{
    domain::price_list::PriceList, domain::product::Product, domain::product_price::ProductPrice,
    domain::uom::Uom, infrastructure::repositories::price_list_repository::SqlxPriceListRepository,
    infrastructure::repositories::product_price_repository::SqlxProductPriceRepository,
    infrastructure::repositories::product_repository::SqlxProductRepository,
    infrastructure::repositories::uom_repository::SqlxUomRepository,
    ports::price_list_repository::PriceListRepository,
    ports::product_price_repository::ProductPriceRepository,
    ports::product_repository::ProductRepository, ports::uom_repository::UomRepository,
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
    sqlx::query("DELETE FROM product_prices")
        .execute(pool)
        .await
        .expect("reset tabel product_prices harus sukses");
    sqlx::query("DELETE FROM price_lists")
        .execute(pool)
        .await
        .expect("reset tabel price_lists harus sukses");
    sqlx::query("DELETE FROM products")
        .execute(pool)
        .await
        .expect("reset tabel products harus sukses");
    sqlx::query("DELETE FROM uoms")
        .execute(pool)
        .await
        .expect("reset tabel uoms harus sukses");
}

#[tokio::test]
#[serial]
async fn repository_product_price_menyimpan_dan_menghapus() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let uom_repo = SqlxUomRepository::new(pool.clone());
    let uom = Uom::new("PCS", "Pieces", Some("pcs".into())).expect("data valid");
    uom_repo
        .create(&uom)
        .await
        .expect("insert uom harus sukses");

    let product_repo = SqlxProductRepository::new(pool.clone());
    let product = Product::new(
        "SKU-PP",
        "Produk",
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

    let repo = SqlxProductPriceRepository::new(pool.clone());
    let price = ProductPrice::new(
        price_list.id,
        product.id,
        uom.id,
        BigDecimal::from(10),
        BigDecimal::from(100),
    )
    .expect("data valid");
    repo.create(&price)
        .await
        .expect("insert harga harus sukses");

    let tersimpan = repo
        .find_by_id(price.id)
        .await
        .expect("select harus sukses")
        .expect("harga harus ada");
    assert_eq!(tersimpan.sell_price, BigDecimal::from(100));

    let daftar = repo
        .list(Some(price_list.id), None, None, 10, 0)
        .await
        .expect("list harus sukses");
    assert_eq!(daftar.len(), 1);
    assert_eq!(
        repo.count(Some(price_list.id), None, None)
            .await
            .expect("count harus sukses"),
        1
    );

    repo.delete(price.id).await.expect("hapus harus sukses");
    assert!(
        repo.find_by_id(price.id)
            .await
            .expect("select harus sukses")
            .is_none()
    );
}
