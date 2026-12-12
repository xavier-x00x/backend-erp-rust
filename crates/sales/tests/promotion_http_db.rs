use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use sales::presentation::routes::router;
use serde_json::{Value, json};
use serial_test::serial;
use shared::{config::Config, state::AppState};
use sqlx::MySqlPool;
use tower::ServiceExt;
use uuid::Uuid;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL).await.expect("db")
}

async fn reset_all(pool: &MySqlPool) {
    let mut conn = pool.acquire().await.expect("conn");
    sqlx::query("SET FOREIGN_KEY_CHECKS = 0")
        .execute(&mut *conn)
        .await
        .expect("matikan fk");
    for statement in [
        "DELETE FROM promotions_products",
        "DELETE FROM promotions",
        "DELETE FROM products WHERE sku LIKE 'SKU-PROMO-%'",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(statement))
            .execute(&mut *conn)
            .await
            .expect("reset tabel");
    }
    sqlx::query("SET FOREIGN_KEY_CHECKS = 1")
        .execute(&mut *conn)
        .await
        .expect("nyalakan fk");
}

async fn seed_product(pool: &MySqlPool) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO products (id, sku, name, price, stock_quantity, is_active) \
         VALUES (?, ?, 'Produk Promo', 10000, 10, TRUE)",
    )
    .bind(id.to_string())
    .bind(format!("SKU-PROMO-{id}"))
    .execute(pool)
    .await
    .expect("seed produk");

    id
}

async fn send(
    app: &axum::Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let builder = Request::builder().method(method).uri(uri);
    let req = match body {
        Some(body) => builder
            .header("content-type", "application/json")
            .body(Body::from(body.to_string())),
        None => builder.body(Body::empty()),
    }
    .expect("request valid");

    let res = app.clone().oneshot(req).await.expect("handler berjalan");
    let status = res.status();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .expect("body terbaca");

    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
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
async fn promotion_crud_dan_pencarian() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/promotions",
        Some(json!({
            "code": "  PROMO-1  ",
            "name": "  Diskon 10%  ",
            "description": "  deskripsi  ",
            "promotion_type": "percentage",
            "value": "10.00",
            "start_date": "2026-01-01T00:00:00Z",
            "end_date": "2026-12-31T23:59:59Z",
            "is_active": true,
            "usage_limit": 5,
            "priority": 7,
            "is_stackable": true,
            "apply_multiple": true,
            "max_applications": 3,
            "product_ids": []
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(response["data"]["code"], "PROMO-1");
    assert_eq!(response["data"]["name"], "Diskon 10%");
    assert_eq!(response["data"]["description"], "deskripsi");
    assert_eq!(response["data"]["promotion_type"], "percentage");
    assert_eq!(response["data"]["value"], "10.00");
    assert_eq!(response["data"]["is_active"], true);
    assert_eq!(response["data"]["usage_limit"], 5);
    assert_eq!(response["data"]["times_used"], 0);
    assert_eq!(response["data"]["priority"], 7);
    assert_eq!(response["data"]["is_stackable"], true);
    assert_eq!(response["data"]["apply_multiple"], true);
    assert_eq!(response["data"]["max_applications"], 3);
    let id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/sales/promotions",
        Some(
            json!({ "code": "PROMO-2", "name": "Promo 2", "promotion_type": "fixed_amount",
            "value": "5000.00", "start_date": "2026-01-01T00:00:00Z",
            "end_date": "2026-12-31T23:59:59Z" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, response) = send(&app, "GET", "/api/v1/sales/promotions", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"].as_array().expect("array").len(), 2);

    let (status, response) =
        send(&app, "GET", &format!("/api/v1/sales/promotions/{id}"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["id"], id);

    let (status, response) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/promotions/{id}"),
        Some(json!({
            "code": "PROMO-1",
            "name": "  Diskon 15%  ",
            "promotion_type": "percentage",
            "value": "15.00",
            "start_date": "2026-02-01T00:00:00Z",
            "end_date": "2026-11-30T23:59:59Z",
            "is_active": false,
            "usage_limit": 10,
            "times_used": 0,
            "product_ids": []
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["data"]["name"], "Diskon 15%");
    assert_eq!(response["data"]["value"], "15.00");
    assert_eq!(response["data"]["is_active"], false);
    assert_eq!(response["data"]["usage_limit"], 10);

    let (status, _) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/promotions/{}", Uuid::now_v7()),
        Some(json!({
            "code": "X", "name": "X", "promotion_type": "fixed_amount", "value": "1.00",
            "start_date": "2026-01-01T00:00:00Z", "end_date": "2026-12-31T23:59:59Z",
            "is_active": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send(
        &app,
        "DELETE",
        &format!("/api/v1/sales/promotions/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, response) =
        send(&app, "GET", &format!("/api/v1/sales/promotions/{id}"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["is_active"], false);

    let (status, _) = send(
        &app,
        "DELETE",
        &format!("/api/v1/sales/promotions/{}", Uuid::now_v7()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
#[serial]
async fn promotion_menolak_input_tidak_valid() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    // Tipe tidak dikenal.
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/promotions",
        Some(json!({
            "code": "P1", "name": "Promo", "promotion_type": "diskon_hebat",
            "value": "10.00", "start_date": "2026-01-01T00:00:00Z",
            "end_date": "2026-12-31T23:59:59Z"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    // Persentase lebih dari 100.
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/promotions",
        Some(json!({
            "code": "P2", "name": "Promo", "promotion_type": "percentage",
            "value": "150.00", "start_date": "2026-01-01T00:00:00Z",
            "end_date": "2026-12-31T23:59:59Z"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    // Nilai negatif.
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/sales/promotions",
        Some(json!({
            "code": "P3", "name": "Promo", "promotion_type": "fixed_amount",
            "value": "-1.00", "start_date": "2026-01-01T00:00:00Z",
            "end_date": "2026-12-31T23:59:59Z"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Periode terbalik.
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/sales/promotions",
        Some(json!({
            "code": "P4", "name": "Promo", "promotion_type": "fixed_amount",
            "value": "1.00", "start_date": "2026-12-31T00:00:00Z",
            "end_date": "2026-01-01T00:00:00Z"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Kode duplikat.
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/sales/promotions",
        Some(json!({
            "code": "P5", "name": "Promo", "promotion_type": "fixed_amount",
            "value": "1.00", "start_date": "2026-01-01T00:00:00Z",
            "end_date": "2026-12-31T23:59:59Z"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/promotions",
        Some(json!({
            "code": "P5", "name": "Promo Lain", "promotion_type": "fixed_amount",
            "value": "2.00", "start_date": "2026-01-01T00:00:00Z",
            "end_date": "2026-12-31T23:59:59Z"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(response["errors"][0]["code"], "ERR_CONFLICT");

    // Kuota terlampaui saat update.
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/promotions",
        Some(json!({
            "code": "P6", "name": "Promo", "promotion_type": "fixed_amount",
            "value": "1.00", "start_date": "2026-01-01T00:00:00Z",
            "end_date": "2026-12-31T23:59:59Z", "usage_limit": 2
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = response["data"]["id"].as_str().expect("id ada").to_string();
    let (status, response) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/promotions/{id}"),
        Some(json!({
            "code": "P6", "name": "Promo", "promotion_type": "fixed_amount",
            "value": "1.00", "start_date": "2026-01-01T00:00:00Z",
            "end_date": "2026-12-31T23:59:59Z", "usage_limit": 2,
            "is_active": true, "times_used": 3
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");
}

#[tokio::test]
#[serial]
async fn promotion_rollback_bila_relasi_produk_gagal() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/promotions",
        Some(json!({
            "code": "P-ROLLBACK", "name": "Promo Rollback", "promotion_type": "fixed_amount",
            "value": "1.00", "start_date": "2026-01-01T00:00:00Z",
            "end_date": "2026-12-31T23:59:59Z",
            "product_ids": [Uuid::now_v7().to_string()]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    let (status, response) = send(&app, "GET", "/api/v1/sales/promotions", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"].as_array().expect("array").len(), 0);

    // Buat promo valid dulu, lalu update dengan produk tidak ada harus gagal
    // tanpa mengubah relasi yang lama.
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/promotions",
        Some(json!({
            "code": "P-VALID", "name": "Promo Valid", "promotion_type": "fixed_amount",
            "value": "1.00", "start_date": "2026-01-01T00:00:00Z",
            "end_date": "2026-12-31T23:59:59Z",
            "product_ids": []
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = response["data"]["id"].as_str().expect("id ada").to_string();

    let (status, response) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/promotions/{id}"),
        Some(json!({
            "code": "P-VALID", "name": "Promo Valid", "promotion_type": "fixed_amount",
            "value": "1.00", "start_date": "2026-01-01T00:00:00Z",
            "end_date": "2026-12-31T23:59:59Z",
            "is_active": true,
            "product_ids": [Uuid::now_v7().to_string()]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");

    let (status, response) =
        send(&app, "GET", &format!("/api/v1/sales/promotions/{id}"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        response["data"]["product_ids"]
            .as_array()
            .expect("daftar produk ada")
            .len(),
        0
    );
}

#[tokio::test]
#[serial]
async fn promotion_semua_tipe_dapat_dibuat() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    for (code, promotion_type, value) in [
        ("P-PERCENT", "percentage", "10.00"),
        ("P-FIXED", "fixed_amount", "5000.00"),
        ("P-BXGY", "buy_x_get_y", "1.00"),
    ] {
        let (status, response) = send(
            &app,
            "POST",
            "/api/v1/sales/promotions",
            Some(json!({
                "code": code, "name": code, "promotion_type": promotion_type,
                "value": value, "start_date": "2026-01-01T00:00:00Z",
                "end_date": "2026-12-31T23:59:59Z"
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{response}");
        assert_eq!(response["data"]["promotion_type"], promotion_type);
        assert_eq!(response["data"]["value"], value);
    }
}

#[tokio::test]
#[serial]
async fn promotion_menyimpan_relasi_produk() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let product_id = seed_product(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/promotions",
        Some(json!({
            "code": "P-REL", "name": "Promo Relasi", "promotion_type": "fixed_amount",
            "value": "1.00", "start_date": "2026-01-01T00:00:00Z",
            "end_date": "2026-12-31T23:59:59Z",
            "product_ids": [product_id.to_string(), product_id.to_string()]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    let ids = response["data"]["product_ids"]
        .as_array()
        .expect("daftar produk ada");
    assert_eq!(ids.len(), 1, "produk duplikat dideduplikasi");
    assert_eq!(ids[0], product_id.to_string());

    let id = response["data"]["id"].as_str().expect("id ada").to_string();
    let (status, response) =
        send(&app, "GET", &format!("/api/v1/sales/promotions/{id}"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["product_ids"][0], product_id.to_string());

    let (status, response) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/promotions/{id}"),
        Some(json!({
            "code": "P-REL", "name": "Promo Relasi", "promotion_type": "fixed_amount",
            "value": "1.00", "start_date": "2026-01-01T00:00:00Z",
            "end_date": "2026-12-31T23:59:59Z",
            "is_active": true,
            "product_ids": []
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(
        response["data"]["product_ids"]
            .as_array()
            .expect("daftar produk ada")
            .len(),
        0
    );
}

#[tokio::test]
#[serial]
async fn promotion_menyimpan_split_beban_supplier() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let supplier_id = Uuid::now_v7();
    sqlx::query("INSERT INTO suppliers (id, code, name) VALUES (?, ?, 'Supplier Uji')")
        .bind(supplier_id.to_string())
        .bind(format!("SUP-UJI-{supplier_id}"))
        .execute(&pool)
        .await
        .expect("seed supplier");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/promotions",
        Some(json!({
            "code": "P-SPLIT",
            "name": "Promo Split",
            "promotion_type": "percentage",
            "value": "10.00",
            "start_date": "2026-01-01T00:00:00Z",
            "end_date": "2026-12-31T23:59:59Z",
            "sponsor_supplier_id": supplier_id,
            "supplier_funding_pct": "30.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    assert_eq!(
        response["data"]["sponsor_supplier_id"],
        supplier_id.to_string()
    );
    assert_eq!(response["data"]["supplier_funding_pct"], "30.00");

    let id = response["data"]["id"].as_str().expect("id ada").to_string();

    // Update mengganti nilai split beban.
    let (status, response) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/promotions/{id}"),
        Some(json!({
            "code": "P-SPLIT",
            "name": "Promo Split",
            "promotion_type": "percentage",
            "value": "10.00",
            "start_date": "2026-01-01T00:00:00Z",
            "end_date": "2026-12-31T23:59:59Z",
            "is_active": true,
            "sponsor_supplier_id": supplier_id,
            "supplier_funding_pct": "50.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["data"]["supplier_funding_pct"], "50.00");

    // Update tanpa sponsor membersihkan sponsor dan mereset persentase ke 0.
    let (status, response) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/promotions/{id}"),
        Some(json!({
            "code": "P-SPLIT",
            "name": "Promo Split",
            "promotion_type": "percentage",
            "value": "10.00",
            "start_date": "2026-01-01T00:00:00Z",
            "end_date": "2026-12-31T23:59:59Z",
            "is_active": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert!(response["data"]["sponsor_supplier_id"].is_null());
    assert_eq!(response["data"]["supplier_funding_pct"], "0");

    // Sponsor tidak valid menghasilkan 422.
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/promotions",
        Some(json!({
            "code": "P-SPLIT-BAD",
            "name": "Promo Split Bad",
            "promotion_type": "percentage",
            "value": "10.00",
            "start_date": "2026-01-01T00:00:00Z",
            "end_date": "2026-12-31T23:59:59Z",
            "sponsor_supplier_id": Uuid::now_v7()
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{response}");
    assert_eq!(response["errors"][0]["code"], "ERR_VALIDATION");
}
