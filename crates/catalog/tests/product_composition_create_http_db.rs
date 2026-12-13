//! Test HTTP create komposisi produk (BOM) terhadap MySQL lokal `noto_test`.

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use bigdecimal::BigDecimal;
use catalog::{
    domain::product::Product,
    domain::uom::Uom,
    infrastructure::repositories::{
        product_repository::SqlxProductRepository, uom_repository::SqlxUomRepository,
    },
    ports::{product_repository::ProductRepository, uom_repository::UomRepository},
    presentation::routes::router,
};
use serde_json::{Value, json};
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
    for statement in [
        "DELETE FROM product_compositions",
        "DELETE FROM products",
        "DELETE FROM uoms",
    ] {
        sqlx::query(statement)
            .execute(&mut *conn)
            .await
            .expect("reset tabel catalog");
    }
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
async fn post_product_composition_mengembalikan_201_dan_menyimpan_uom() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let product_repo = SqlxProductRepository::new(pool.clone());
    let product = Product::new(
        "BOM-P",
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
    let component = Product::new(
        "BOM-C",
        "Komponen",
        None,
        None,
        None,
        BigDecimal::from(2),
        None,
        0,
        true,
    )
    .expect("data valid");
    product_repo
        .create(&product)
        .await
        .expect("seed produk harus sukses");
    product_repo
        .create(&component)
        .await
        .expect("seed komponen harus sukses");

    let uom = Uom::new("PCS-BOM", "Pieces", None).expect("data valid");
    SqlxUomRepository::new(pool.clone())
        .create(&uom)
        .await
        .expect("seed uom harus sukses");

    let app = router().with_state(AppState::new(pool.clone(), config()));

    let request = Request::builder()
        .method("POST")
        .uri("/api/v1/catalog/product-compositions")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "product_id": product.id,
                "component_product_id": component.id,
                "quantity": "2.50",
                "scrap_percentage": "5.00",
                "uom_id": uom.id
            })
            .to_string(),
        ))
        .expect("request valid");

    let response = app.oneshot(request).await.expect("handler berjalan");
    assert_eq!(response.status(), StatusCode::CREATED);

    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body terbaca");
    let body: Value = serde_json::from_slice(&bytes).expect("body JSON valid");
    assert_eq!(body["data"]["parent_product_id"], product.id.to_string());
    assert_eq!(body["data"]["uom_id"], uom.id.to_string());

    let (parent_id, quantity, scrap_percentage, uom_id): (String, BigDecimal, BigDecimal, String) =
        sqlx::query_as(
            "SELECT parent_product_id, quantity, scrap_percentage, uom_id \
             FROM product_compositions WHERE parent_product_id = ?",
        )
        .bind(product.id.to_string())
        .fetch_one(&pool)
        .await
        .expect("komposisi tersimpan");

    assert_eq!(parent_id, product.id.to_string());
    assert_eq!(quantity, "2.50".parse::<BigDecimal>().unwrap());
    assert_eq!(scrap_percentage, "5.00".parse::<BigDecimal>().unwrap());
    assert_eq!(uom_id, uom.id.to_string());
}
