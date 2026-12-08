//! Test integrasi repository produk terhadap MySQL lokal `noto_test`.

use bigdecimal::BigDecimal;
use catalog::{
    domain::product::Product,
    infrastructure::repositories::product_repository::SqlxProductRepository,
    ports::product_repository::ProductRepository,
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

async fn reset_products(pool: &MySqlPool) {
    sqlx::query("DELETE FROM products")
        .execute(pool)
        .await
        .expect("reset tabel products harus sukses");
}

#[tokio::test]
#[serial]
async fn repository_product_menyimpan_dan_membaca_kembali() {
    let pool = test_pool().await;
    reset_products(&pool).await;
    let repo = SqlxProductRepository::new(pool.clone());

    let product = Product::new(
        "SKU-001",
        "Produk A",
        Some("deskripsi".into()),
        None,
        None,
        BigDecimal::from(12500i64),
        Some(BigDecimal::from(10000i64)),
        5,
        true,
    )
    .expect("data valid");
    repo.create(&product).await.expect("insert harus sukses");

    let tersimpan = repo
        .find_by_id(product.id)
        .await
        .expect("select harus sukses")
        .expect("produk harus ada");
    assert_eq!(tersimpan.sku, "SKU-001");
    assert!(tersimpan.is_active);

    let daftar = repo
        .list(&Default::default(), 10, 0)
        .await
        .expect("list harus sukses");
    assert_eq!(daftar.len(), 1);
    assert_eq!(
        repo.count(&Default::default())
            .await
            .expect("count harus sukses"),
        1
    );

    repo.set_active(product.id, false)
        .await
        .expect("update harus sukses");
    let nonaktif = repo
        .find_by_id(product.id)
        .await
        .expect("select harus sukses")
        .expect("produk harus ada");
    assert!(!nonaktif.is_active);
}

#[tokio::test]
#[serial]
async fn repository_product_menolak_sku_duplikat() {
    let pool = test_pool().await;
    reset_products(&pool).await;
    let repo = SqlxProductRepository::new(pool);

    let pertama = Product::new(
        "SKU",
        "Produk 1",
        None,
        None,
        None,
        BigDecimal::from(10),
        None,
        0,
        true,
    )
    .expect("data valid");
    repo.create(&pertama).await.expect("insert pertama sukses");

    let kedua = Product::new(
        "sku",
        "Produk 2",
        None,
        None,
        None,
        BigDecimal::from(12),
        None,
        0,
        true,
    )
    .expect("data valid");
    let err = repo
        .create(&kedua)
        .await
        .expect_err("SKU sama harus ditolak unique index");

    assert!(matches!(err, AppError::Conflict(_)));
}

#[tokio::test]
#[serial]
async fn repository_product_filter_pencarian() {
    let pool = test_pool().await;
    reset_products(&pool).await;
    let repo = SqlxProductRepository::new(pool);

    let pertama = Product::new(
        "ABC-1",
        "Alpha",
        None,
        None,
        None,
        BigDecimal::from(10),
        None,
        0,
        true,
    )
    .expect("data valid");
    let kedua = Product::new(
        "XYZ-2",
        "Beta",
        None,
        None,
        None,
        BigDecimal::from(12),
        None,
        0,
        true,
    )
    .expect("data valid");
    repo.create(&pertama).await.expect("insert pertama sukses");
    repo.create(&kedua).await.expect("insert kedua sukses");

    let filter = catalog::ports::product_repository::ProductFilter {
        search: Some("ABC".into()),
        ..Default::default()
    };
    let hasil = repo.list(&filter, 10, 0).await.expect("list harus sukses");
    assert_eq!(hasil.len(), 1);
    assert_eq!(hasil[0].sku, "ABC-1");
}
