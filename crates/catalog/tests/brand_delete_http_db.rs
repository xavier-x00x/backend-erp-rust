//! Test HTTP `DELETE /api/v1/catalog/brands/{id}` terhadap MySQL lokal
//! `noto_test`: hapus ulang harus tetap sukses, id asing harus `404`.

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use catalog::{
    domain::brand::Brand, infrastructure::repositories::brand_repository::SqlxBrandRepository,
    ports::brand_repository::BrandRepository, presentation::routes::router,
};
use serial_test::serial;
use shared::{config::Config, state::AppState};
use sqlx::MySqlPool;
use tower::ServiceExt;
use uuid::Uuid;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL)
        .await
        .expect("database noto_test harus bisa diakses")
}

/// Hanya baris buatan test ini yang dibersihkan.
async fn bersihkan(pool: &MySqlPool) {
    sqlx::query("DELETE FROM brands WHERE name LIKE 'uji-hapus-%'")
        .execute(pool)
        .await
        .expect("reset brands sukses");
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

async fn hapus(app: &axum::Router, id: &str) -> StatusCode {
    let request = Request::builder()
        .method("DELETE")
        .uri(format!("/api/v1/catalog/brands/{id}"))
        .body(Body::empty())
        .expect("request valid");

    app.clone()
        .oneshot(request)
        .await
        .expect("handler berjalan")
        .status()
}

#[tokio::test]
#[serial]
async fn hapus_brand_dua_kali_tetap_204_dan_id_asing_404() {
    let pool = test_pool().await;
    bersihkan(&pool).await;

    let brand = Brand::new(format!("uji-hapus-{}", Uuid::now_v7()), None).expect("data valid");
    let repo = SqlxBrandRepository::new(pool.clone());
    repo.create(&brand).await.expect("seed brand sukses");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let id = brand.id.to_string();
    assert_eq!(hapus(&app, &id).await, StatusCode::NO_CONTENT);
    // Brand sudah nonaktif, tetapi hapus ulang tetap sukses.
    assert_eq!(hapus(&app, &id).await, StatusCode::NO_CONTENT);

    let tersimpan = repo
        .find_by_id(brand.id)
        .await
        .expect("select sukses")
        .expect("brand harus tetap ada");
    assert!(!tersimpan.is_active, "brand harus nonaktif");

    assert_eq!(
        hapus(&app, &Uuid::now_v7().to_string()).await,
        StatusCode::NOT_FOUND
    );

    bersihkan(&pool).await;
}
