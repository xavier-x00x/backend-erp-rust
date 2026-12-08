//! Test HTTP route PUT update tax, uom, product, dan price_list terhadap MySQL lokal `noto_test`.

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use catalog::presentation::routes::router;
use catalog::{
    domain::price_list::PriceList, domain::product::Product, domain::tax::Tax, domain::uom::Uom,
    infrastructure::repositories::{
        price_list_repository::SqlxPriceListRepository, product_repository::SqlxProductRepository,
        tax_repository::SqlxTaxRepository, uom_repository::SqlxUomRepository,
    },
    ports::{
        price_list_repository::PriceListRepository, product_repository::ProductRepository,
        tax_repository::TaxRepository, uom_repository::UomRepository,
    },
};
use bigdecimal::BigDecimal;
use serde_json::json;
use serial_test::serial;
use shared::{config::Config, state::AppState};
use sqlx::MySqlPool;
use tower::ServiceExt;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL)
        .await
        .expect("database noto_test harus bisa diakses")
}

async fn reset_all(pool: &MySqlPool) {
    let mut conn = pool.acquire().await.expect("koneksi harus tersedia");
    sqlx::query("SET FOREIGN_KEY_CHECKS = 0")
        .execute(&mut *conn)
        .await
        .expect("matikan FK sementara");
    sqlx::query("DELETE FROM product_prices").execute(&mut *conn).await.expect("reset product_prices");
    sqlx::query("DELETE FROM products").execute(&mut *conn).await.expect("reset products");
    sqlx::query("DELETE FROM price_lists").execute(&mut *conn).await.expect("reset price_lists");
    sqlx::query("DELETE FROM taxes").execute(&mut *conn).await.expect("reset taxes");
    sqlx::query("DELETE FROM uoms").execute(&mut *conn).await.expect("reset uoms");
    sqlx::query("SET FOREIGN_KEY_CHECKS = 1")
        .execute(&mut *conn)
        .await
        .expect("aktifkan FK");
}

fn config() -> Config {
    Config {
        app_port: 0,
        database_url: TEST_DATABASE_URL.to_string(),
        jwt_secret: "rahasia-uji-minimal-32-karakter-ya".to_string(),
        jwt_expiry_seconds: 3600,
    }
}

#[tokio::test]
#[serial]
async fn put_tax_mengembalikan_200_dan_memperbarui() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let tax = Tax::new("PPN", "Pajak Pertambahan Nilai", "11.00".parse().expect("desimal valid"))
        .expect("data valid");
    SqlxTaxRepository::new(pool.clone())
        .create(&tax)
        .await
        .expect("seed pajak harus sukses");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let request = Request::builder()
        .method("PUT")
        .uri(format!("/api/v1/catalog/taxes/{}", tax.id))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "code": "  PPH  ",
                "name": "  Pajak Penghasilan  ",
                "rate": "5.00",
                "is_active": false
            })
            .to_string(),
        ))
        .expect("request valid");

    let response = app.oneshot(request).await.expect("handler berjalan");
    assert_eq!(response.status(), StatusCode::OK);

    let tersimpan = SqlxTaxRepository::new(pool.clone())
        .find_by_id(tax.id)
        .await
        .expect("select harus sukses")
        .expect("pajak harus ada");
    assert_eq!(tersimpan.code, "PPH");
    assert_eq!(tersimpan.name, "Pajak Penghasilan");
    assert!(!tersimpan.is_active);
}

#[tokio::test]
#[serial]
async fn put_uom_mengembalikan_200_dan_memperbarui() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let uom = Uom::new("PCS", "Pieces", None).expect("data valid");
    SqlxUomRepository::new(pool.clone())
        .create(&uom)
        .await
        .expect("seed satuan harus sukses");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let request = Request::builder()
        .method("PUT")
        .uri(format!("/api/v1/catalog/uoms/{}", uom.id))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "code": "  KG  ",
                "name": "  Kilogram  ",
                "abbreviation": "kg",
                "is_active": false
            })
            .to_string(),
        ))
        .expect("request valid");

    let response = app.oneshot(request).await.expect("handler berjalan");
    assert_eq!(response.status(), StatusCode::OK);

    let tersimpan = SqlxUomRepository::new(pool.clone())
        .find_by_id(uom.id)
        .await
        .expect("select harus sukses")
        .expect("satuan harus ada");
    assert_eq!(tersimpan.code, "KG");
    assert_eq!(tersimpan.name, "Kilogram");
    assert_eq!(tersimpan.abbreviation.as_deref(), Some("kg"));
    assert!(!tersimpan.is_active);
}

#[tokio::test]
#[serial]
async fn put_product_mengembalikan_200_dan_memperbarui() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let product = Product::new(
        "SKU-001",
        "Produk A",
        None,
        None,
        None,
        "100".parse().expect("desimal valid"),
        None,
        0,
        true,
    )
    .expect("data valid");
    SqlxProductRepository::new(pool.clone())
        .create(&product)
        .await
        .expect("seed produk harus sukses");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let request = Request::builder()
        .method("PUT")
        .uri(format!("/api/v1/catalog/products/{}", product.id))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "sku": "  SKU-002  ",
                "name": "  Produk B  ",
                "description": "deskripsi",
                "category_id": null,
                "brand_id": null,
                "price": "200",
                "cost_price": "150",
                "stock_quantity": 5,
                "is_tracked": false,
                "is_active": false
            })
            .to_string(),
        ))
        .expect("request valid");

    let response = app.oneshot(request).await.expect("handler berjalan");
    assert_eq!(response.status(), StatusCode::OK);

    let tersimpan = SqlxProductRepository::new(pool.clone())
        .find_by_id(product.id)
        .await
        .expect("select harus sukses")
        .expect("produk harus ada");
    assert_eq!(tersimpan.sku, "SKU-002");
    assert_eq!(tersimpan.name, "Produk B");
    assert_eq!(tersimpan.stock_quantity, 5);
    assert!(!tersimpan.is_tracked);
    assert!(!tersimpan.is_active);
}

#[tokio::test]
#[serial]
async fn put_price_list_mengembalikan_200_dan_memperbarui() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let price_list = PriceList::new("Lama", None, None, None).expect("data valid");
    SqlxPriceListRepository::new(pool.clone())
        .create(&price_list)
        .await
        .expect("seed daftar harga harus sukses");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let request = Request::builder()
        .method("PUT")
        .uri(format!("/api/v1/catalog/price-lists/{}", price_list.id))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "name": "  Baru  ",
                "description": "deskripsi",
                "starts_at": "2026-01-01T00:00:00Z",
                "ends_at": "2026-01-02T00:00:00Z",
                "is_active": false
            })
            .to_string(),
        ))
        .expect("request valid");

    let response = app.oneshot(request).await.expect("handler berjalan");
    assert_eq!(response.status(), StatusCode::OK);

    let tersimpan = SqlxPriceListRepository::new(pool.clone())
        .find_by_id(price_list.id)
        .await
        .expect("select harus sukses")
        .expect("daftar harga harus ada");
    assert_eq!(tersimpan.name, "Baru");
    assert_eq!(tersimpan.description.as_deref(), Some("deskripsi"));
    assert!(tersimpan.starts_at.is_some());
    assert!(!tersimpan.is_active);
}

#[tokio::test]
#[serial]
async fn put_tax_id_tidak_valid_mengembalikan_422() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let request = Request::builder()
        .method("PUT")
        .uri("/api/v1/catalog/taxes/bukan-uuid")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "code": "PPN",
                "name": "PPN",
                "rate": "0",
                "is_active": true
            })
            .to_string(),
        ))
        .expect("request valid");

    let response = app.oneshot(request).await.expect("handler berjalan");
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}
