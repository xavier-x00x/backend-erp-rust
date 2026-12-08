//! Test integrasi repository konversi satuan produk terhadap MySQL lokal `noto_test`.

use bigdecimal::BigDecimal;
use catalog::{
    domain::product::Product, domain::product_uom_conversion::ProductUomConversion,
    domain::uom::Uom, infrastructure::repositories::product_repository::SqlxProductRepository,
    infrastructure::repositories::product_uom_conversion_repository::SqlxProductUomConversionRepository,
    infrastructure::repositories::uom_repository::SqlxUomRepository,
    ports::product_repository::ProductRepository,
    ports::product_uom_conversion_repository::ProductUomConversionRepository,
    ports::uom_repository::UomRepository,
};
use serial_test::serial;
use sqlx::MySqlPool;
use std::str::FromStr;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL)
        .await
        .expect("database noto_test harus bisa diakses")
}

async fn reset_all(pool: &MySqlPool) {
    sqlx::query("DELETE FROM product_uom_conversions")
        .execute(pool)
        .await
        .expect("reset tabel product_uom_conversions harus sukses");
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
async fn repository_product_uom_conversion_menyimpan_dan_menghapus() {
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
        "SKU-PUC",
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

    let repo = SqlxProductUomConversionRepository::new(pool.clone());
    let conversion = ProductUomConversion::new(
        product.id,
        uom.id,
        BigDecimal::from_str("2.5").expect("desimal valid"),
        Some("BC".into()),
        BigDecimal::from(10),
        BigDecimal::from(5),
        BigDecimal::from(2),
        BigDecimal::from_str("1.25").expect("desimal valid"),
        true,
        3,
    )
    .expect("data valid");
    repo.create(&conversion)
        .await
        .expect("insert konversi harus sukses");

    let tersimpan = repo
        .find_by_id(conversion.id)
        .await
        .expect("select harus sukses")
        .expect("konversi harus ada");
    assert!(tersimpan.is_stackable);

    let daftar = repo
        .list(Some(product.id), None, 10, 0)
        .await
        .expect("list harus sukses");
    assert_eq!(daftar.len(), 1);
    assert_eq!(
        repo.count(Some(product.id), None)
            .await
            .expect("count harus sukses"),
        1
    );

    repo.delete(conversion.id)
        .await
        .expect("hapus harus sukses");
    assert!(
        repo.find_by_id(conversion.id)
            .await
            .expect("select harus sukses")
            .is_none()
    );
}
