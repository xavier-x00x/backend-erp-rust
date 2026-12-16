//! Test integrasi repository komposisi produk terhadap MySQL lokal `noto_test`.

use bigdecimal::BigDecimal;
use catalog::{
    domain::product::Product, domain::product_composition::ProductComposition,
    infrastructure::repositories::product_composition_repository::SqlxProductCompositionRepository,
    infrastructure::repositories::product_repository::SqlxProductRepository,
    ports::product_composition_repository::ProductCompositionRepository,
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
    let mut conn = pool.acquire().await.expect("conn");
    sqlx::query("SET FOREIGN_KEY_CHECKS = 0")
        .execute(&mut *conn)
        .await
        .expect("matikan fk");
    for statement in [
        "DELETE FROM product_compositions",
        "DELETE FROM products",
        "DELETE FROM work_centers",
        "DELETE FROM uoms",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(statement))
            .execute(&mut *conn)
            .await
            .expect("reset tabel harus sukses");
    }
    sqlx::query("SET FOREIGN_KEY_CHECKS = 1")
        .execute(&mut *conn)
        .await
        .expect("nyalakan fk");
}

#[tokio::test]
#[serial]
async fn repository_product_composition_menyimpan_dan_menghapus() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let product_repo = SqlxProductRepository::new(pool.clone());
    let product = Product::new(
        "SKU-P",
        "Produk",
        None,
        None,
        None,
        BigDecimal::from(10),
        None,
        true,
    )
    .expect("data valid");
    let component = Product::new(
        "SKU-C",
        "Komponen",
        None,
        None,
        None,
        BigDecimal::from(2),
        None,
        true,
    )
    .expect("data valid");
    product_repo
        .create(&product)
        .await
        .expect("insert produk harus sukses");
    product_repo
        .create(&component)
        .await
        .expect("insert komponen harus sukses");

    let uom_id = uuid::Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO uoms (id, code, name) VALUES (?, ?, ?)")
        .bind(&uom_id)
        .bind("PCS-BOM")
        .bind("Pieces")
        .execute(&pool)
        .await
        .expect("insert uom harus sukses");

    let work_center_id = uuid::Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO work_centers (id, name, code, is_active) VALUES (?, ?, ?, ?)")
        .bind(&work_center_id)
        .bind("Dapur")
        .bind("WC-BOM")
        .bind(true)
        .execute(&pool)
        .await
        .expect("insert work center harus sukses");

    let repo = SqlxProductCompositionRepository::new(pool.clone());
    let composition = ProductComposition::new(
        product.id,
        component.id,
        "3.50".parse().expect("desimal valid"),
        "2.50".parse().expect("desimal valid"),
        uuid::Uuid::parse_str(&uom_id).unwrap(),
        Some(uuid::Uuid::parse_str(&work_center_id).unwrap()),
    )
    .expect("data valid");
    repo.create(&composition)
        .await
        .expect("insert komposisi harus sukses");

    let tersimpan = repo
        .find_by_id(composition.id)
        .await
        .expect("select harus sukses")
        .expect("komposisi harus ada");
    assert_eq!(
        tersimpan.quantity,
        "3.50".parse::<BigDecimal>().expect("desimal valid")
    );
    assert_eq!(
        tersimpan.scrap_percentage,
        "2.50".parse::<BigDecimal>().expect("desimal valid")
    );
    assert_eq!(
        tersimpan.work_center_id,
        Some(composition.work_center_id.unwrap())
    );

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

    repo.delete(composition.id)
        .await
        .expect("hapus harus sukses");
    assert!(
        repo.find_by_id(composition.id)
            .await
            .expect("select harus sukses")
            .is_none()
    );
    let soft_deleted: bool =
        sqlx::query_scalar("SELECT deleted_at IS NOT NULL FROM product_compositions WHERE id = ?")
            .bind(composition.id.to_string())
            .fetch_one(&pool)
            .await
            .expect("baris harus tetap ada");
    assert!(soft_deleted);
}
