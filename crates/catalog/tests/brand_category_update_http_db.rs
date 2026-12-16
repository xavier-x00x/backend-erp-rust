//! Test HTTP route PUT update brand dan category terhadap MySQL lokal `noto_test`.

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use catalog::presentation::routes::router;
use catalog::{
    domain::brand::Brand,
    domain::category::Category,
    infrastructure::repositories::{
        brand_repository::SqlxBrandRepository, category_repository::SqlxCategoryRepository,
    },
    ports::{brand_repository::BrandRepository, category_repository::CategoryRepository},
};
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
    sqlx::query("DELETE FROM categories")
        .execute(&mut *conn)
        .await
        .expect("reset categories");
    sqlx::query("DELETE FROM brands")
        .execute(&mut *conn)
        .await
        .expect("reset brands");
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
        smtp: None,
    }
}

#[tokio::test]
#[serial]
async fn put_brand_mengembalikan_200_dan_memperbarui() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let brand = Brand::new("Lama", None).expect("data valid");
    SqlxBrandRepository::new(pool.clone())
        .create(&brand)
        .await
        .expect("seed brand harus sukses");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let request = Request::builder()
        .method("PUT")
        .uri(format!("/api/v1/catalog/brands/{}", brand.id))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "name": "  Baru  ",
                "description": "deskripsi",
                "is_active": false
            })
            .to_string(),
        ))
        .expect("request valid");

    let response = app.oneshot(request).await.expect("handler berjalan");
    assert_eq!(response.status(), StatusCode::OK);

    let tersimpan = SqlxBrandRepository::new(pool.clone())
        .find_by_id(brand.id)
        .await
        .expect("select harus sukses")
        .expect("brand harus ada");
    assert_eq!(tersimpan.name, "Baru");
    assert_eq!(tersimpan.description.as_deref(), Some("deskripsi"));
    assert!(!tersimpan.is_active);
}

#[tokio::test]
#[serial]
async fn put_category_mengembalikan_200_dan_memperbarui() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let category = Category::new("Lama", None, None, 1).expect("data valid");
    SqlxCategoryRepository::new(pool.clone())
        .create(&category)
        .await
        .expect("seed kategori harus sukses");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let request = Request::builder()
        .method("PUT")
        .uri(format!("/api/v1/catalog/categories/{}", category.id))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "name": "  Baru  ",
                "description": "deskripsi",
                "parent_id": null,
                "sort_order": 5,
                "is_active": false
            })
            .to_string(),
        ))
        .expect("request valid");

    let response = app.oneshot(request).await.expect("handler berjalan");
    assert_eq!(response.status(), StatusCode::OK);

    let tersimpan = SqlxCategoryRepository::new(pool.clone())
        .find_by_id(category.id)
        .await
        .expect("select harus sukses")
        .expect("kategori harus ada");
    assert_eq!(tersimpan.name, "Baru");
    assert_eq!(tersimpan.sort_order, 5);
    assert!(!tersimpan.is_active);
}

#[tokio::test]
#[serial]
async fn put_brand_id_tidak_valid_mengembalikan_422() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let request = Request::builder()
        .method("PUT")
        .uri("/api/v1/catalog/brands/bukan-uuid")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "name": "Baru",
                "description": null,
                "is_active": true
            })
            .to_string(),
        ))
        .expect("request valid");

    let response = app.oneshot(request).await.expect("handler berjalan");
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}
