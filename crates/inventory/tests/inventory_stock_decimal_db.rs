//! Uji skala stok pecahan: kolom `inventory_stocks` memakai `DECIMAL(15,3)`.

use bigdecimal::BigDecimal;
use inventory::infrastructure::repositories::inventory_stock_repository::SqlxInventoryStockRepository;
use inventory::ports::inventory_stock_repository::InventoryStockRepository;
use serial_test::serial;
use shared::uow::UnitOfWork;
use sqlx::MySqlPool;
use std::str::FromStr;
use uuid::Uuid;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";

fn dec(v: &str) -> BigDecimal {
    BigDecimal::from_str(v).expect("angka")
}

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL).await.expect("db")
}

async fn reset_all(pool: &MySqlPool) {
    let mut conn = pool.acquire().await.expect("conn");
    sqlx::query("SET FOREIGN_KEY_CHECKS = 0")
        .execute(&mut *conn)
        .await
        .expect("matikan FK");
    for sql in [
        "DELETE FROM inventory_stocks",
        "DELETE FROM warehouses",
        "DELETE FROM products",
    ] {
        sqlx::query(sql).execute(&mut *conn).await.expect("reset");
    }
    sqlx::query("SET FOREIGN_KEY_CHECKS = 1")
        .execute(&mut *conn)
        .await
        .expect("aktifkan FK");
}

async fn seed(pool: &MySqlPool) -> (String, String) {
    let warehouse_id = Uuid::now_v7().to_string();
    let product_id = Uuid::now_v7().to_string();
    let mut conn = pool.acquire().await.expect("conn");
    sqlx::query(
        "INSERT INTO warehouses (id, store_id, code, name, is_active) VALUES (?, NULL, ?, ?, ?)",
    )
    .bind(&warehouse_id)
    .bind("W1")
    .bind("Gudang Uji")
    .bind(true)
    .execute(&mut *conn)
    .await
    .expect("gudang");
    sqlx::query("INSERT INTO products (id, sku, name, price, is_active) VALUES (?, ?, ?, ?, ?)")
        .bind(&product_id)
        .bind("P1")
        .bind("Produk Uji")
        .bind(10.0)
        .bind(true)
        .execute(&mut *conn)
        .await
        .expect("produk");
    (warehouse_id, product_id)
}

#[tokio::test]
#[serial]
async fn stock_keeps_three_decimals_through_add_and_deduct() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let (wh, product) = seed(&pool).await;
    let repo = SqlxInventoryStockRepository::new(pool.clone());
    let wh_id = Uuid::parse_str(&wh).unwrap();
    let prod_id = Uuid::parse_str(&product).unwrap();

    let mut uow = UnitOfWork::begin(&pool).await.unwrap();
    repo.update_stock(&mut uow, wh_id, prod_id, dec("10.5"), dec("5.00"))
        .await
        .unwrap();
    uow.commit().await.unwrap();

    let mut uow = UnitOfWork::begin(&pool).await.unwrap();
    repo.update_stock(&mut uow, wh_id, prod_id, dec("0.125"), dec("5.00"))
        .await
        .unwrap();
    uow.commit().await.unwrap();

    let stock = repo
        .find_by_warehouse_and_product(wh_id, prod_id)
        .await
        .unwrap()
        .expect("stok ada");
    assert_eq!(stock.quantity, dec("10.625"));

    let mut uow = UnitOfWork::begin(&pool).await.unwrap();
    repo.deduct_stock(&mut uow, wh_id, prod_id, dec("0.125"))
        .await
        .unwrap();
    uow.commit().await.unwrap();

    let stock = repo
        .find_by_warehouse_and_product(wh_id, prod_id)
        .await
        .unwrap()
        .expect("stok ada");
    assert_eq!(stock.quantity, dec("10.5"));

    // Potongan melebihi saldo pecahan tetap ditolak 409.
    let mut uow = UnitOfWork::begin(&pool).await.unwrap();
    let err = repo
        .deduct_stock(&mut uow, wh_id, prod_id, dec("10.501"))
        .await
        .expect_err("saldo tidak cukup");
    assert_eq!(err.status().as_u16(), 409);
}

#[tokio::test]
#[serial]
async fn stock_rejects_non_positive_deduction() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let (wh, product) = seed(&pool).await;
    let repo = SqlxInventoryStockRepository::new(pool.clone());

    let mut uow = UnitOfWork::begin(&pool).await.unwrap();
    let err = repo
        .deduct_stock(
            &mut uow,
            Uuid::parse_str(&wh).unwrap(),
            Uuid::parse_str(&product).unwrap(),
            dec("0"),
        )
        .await
        .expect_err("nol ditolak");
    assert_eq!(err.status().as_u16(), 422);
}
