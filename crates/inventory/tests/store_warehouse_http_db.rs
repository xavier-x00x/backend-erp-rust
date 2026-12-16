use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use inventory::presentation::routes::router;
use inventory::{
    domain::store::Store,
    infrastructure::repositories::{
        store_repository::SqlxStoreRepository, warehouse_repository::SqlxWarehouseRepository,
    },
    ports::{store_repository::StoreRepository, warehouse_repository::WarehouseRepository},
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
        .expect("matikan FK");
    sqlx::query("DELETE FROM monthly_ap_balances")
        .execute(&mut *conn)
        .await
        .expect("reset mab");
    sqlx::query("DELETE FROM production_batches")
        .execute(&mut *conn)
        .await
        .expect("reset pb");
    sqlx::query("DELETE FROM stock_opnames")
        .execute(&mut *conn)
        .await
        .expect("reset so");
    sqlx::query("DELETE FROM warehouses")
        .execute(&mut *conn)
        .await
        .expect("reset warehouses");
    sqlx::query("DELETE FROM stores")
        .execute(&mut *conn)
        .await
        .expect("reset stores");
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
async fn store_create_list_get_update_delete() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    // create
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/inventory/stores")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"code":"S1","name":"Toko 1","address":"Jl. A"}).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let id = json["data"]["id"].as_str().unwrap().to_string();

    // get
    let req = Request::builder()
        .method("GET")
        .uri(format!("/api/v1/inventory/stores/{}", id))
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // update
    let req = Request::builder()
        .method("PUT")
        .uri(format!("/api/v1/inventory/stores/{}", id))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"code":"S1","name":"Toko Updated","address":"Jl. B","is_active":false})
                .to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let tersimpan = SqlxStoreRepository::new(pool.clone())
        .find_by_id(uuid::Uuid::parse_str(&id).unwrap())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(tersimpan.name, "Toko Updated");
    assert!(!tersimpan.is_active);

    // delete
    let req = Request::builder()
        .method("DELETE")
        .uri(format!("/api/v1/inventory/stores/{}", id))
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
#[serial]
async fn warehouse_create_list_get_update_delete() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    // seed store
    let store = Store::new("S1", "Toko 1", None).unwrap();
    SqlxStoreRepository::new(pool.clone())
        .create(&store)
        .await
        .unwrap();

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    // create
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/inventory/warehouses")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"store_id": store.id, "code":"W1","name":"Gudang 1"}).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let id = json["data"]["id"].as_str().unwrap().to_string();

    // get
    let req = Request::builder()
        .method("GET")
        .uri(format!("/api/v1/inventory/warehouses/{}", id))
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // update
    let req = Request::builder()
        .method("PUT")
        .uri(format!("/api/v1/inventory/warehouses/{}", id))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"store_id": store.id, "code":"W1","name":"Gudang Updated","is_active":false})
                .to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let tersimpan = SqlxWarehouseRepository::new(pool.clone())
        .find_by_id(uuid::Uuid::parse_str(&id).unwrap())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(tersimpan.name, "Gudang Updated");
    assert!(!tersimpan.is_active);

    // delete
    let req = Request::builder()
        .method("DELETE")
        .uri(format!("/api/v1/inventory/warehouses/{}", id))
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);

    // toko tidak ada harus 422, bukan 500
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/inventory/warehouses")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"store_id": uuid::Uuid::now_v7().to_string(), "code": "W2", "name": "Gudang 2"})
                .to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
}
