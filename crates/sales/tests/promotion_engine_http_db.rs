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
        "DELETE FROM sales_item_promotions",
        "DELETE FROM promotion_usage_logs",
        "DELETE FROM promotion_target_items",
        "DELETE FROM promotion_rewards",
        "DELETE FROM promotion_conditions",
        "DELETE FROM promotions_products",
        "DELETE FROM promotions",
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

async fn seed_promotion(pool: &MySqlPool) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO promotions (id, code, name, type, value, start_date, end_date) \
         VALUES (?, 'P-ENG', 'Promo Engine', 'fixed_amount', 1.00, '2026-01-01 00:00:00', '2026-12-31 23:59:59')",
    )
    .bind(id.to_string())
    .execute(pool)
    .await
    .expect("seed promo");
    id
}

async fn seed_product(pool: &MySqlPool) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO products (id, sku, name, price, stock_quantity, is_active) \
         VALUES (?, ?, 'Produk Promo', 10000, 10, TRUE)",
    )
    .bind(id.to_string())
    .bind(format!("SKU-ENG-{id}"))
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
async fn condition_crud_http() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let promotion_id = seed_promotion(&pool).await;
    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/promotion-conditions",
        Some(json!({
            "promotion_id": promotion_id.to_string(),
            "condition_type": "min_qty",
            "target_type": "product",
            "target_id": null,
            "required_value": "2.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    let id = response["data"]["id"].as_str().expect("id").to_string();

    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/sales/promotion-conditions/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["condition_type"], "min_qty");

    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/sales/promotion-conditions?promotion_id={promotion_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"].as_array().unwrap().len(), 1);

    let (status, _) = send(
        &app,
        "DELETE",
        &format!("/api/v1/sales/promotion-conditions/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[tokio::test]
#[serial]
async fn reward_crud_http() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let promotion_id = seed_promotion(&pool).await;
    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/promotion-rewards",
        Some(json!({
            "promotion_id": promotion_id.to_string(),
            "reward_type": "discount_fixed",
            "target_type": "product",
            "target_id": null,
            "reward_value": "5000.00",
            "max_discount_amount": null,
            "limit_per_customer": null
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    let id = response["data"]["id"].as_str().expect("id").to_string();

    let (status, _) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/promotion-rewards/{id}"),
        Some(json!({
            "promotion_id": promotion_id.to_string(),
            "reward_type": "discount_pct",
            "target_type": "product",
            "target_id": null,
            "reward_value": "10.00",
            "max_discount_amount": "20000.00",
            "limit_per_customer": 2
        })),
    )
    .await;
    // update endpoint ignores promotion_id in body but still ok
    assert_eq!(status, StatusCode::OK, "{response}");

    let (status, _) = send(
        &app,
        "DELETE",
        &format!("/api/v1/sales/promotion-rewards/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[tokio::test]
#[serial]
async fn target_item_and_usage_log_http() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let promotion_id = seed_promotion(&pool).await;
    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let product_id = seed_product(&pool).await;
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/promotion-target-items",
        Some(json!({
            "promotion_id": promotion_id.to_string(),
            "product_id": product_id.to_string(),
            "is_condition": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    let item_id = response["data"]["id"].as_str().expect("id").to_string();
    let (status, _) = send(
        &app,
        "DELETE",
        &format!("/api/v1/sales/promotion-target-items/{item_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/promotion-usage-logs",
        Some(json!({
            "promotion_id": promotion_id.to_string(),
            "customer_id": null,
            "product_id": null,
            "usage_date": "2026-01-01",
            "qty_used": 1
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");

    let (status, response) = send(
        &app,
        "GET",
        &format!("/api/v1/sales/promotion-usage-logs?promotion_id={promotion_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"].as_array().unwrap().len(), 1);

    let (status, _) = send(&app, "GET", "/api/v1/sales/sales-item-promotions", None).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // create sales item promotion with invalid item id -> validation/FK error
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/sales/sales-item-promotions",
        Some(json!({
            "pos_invoice_item_id": Uuid::now_v7().to_string(),
            "promotion_id": promotion_id.to_string(),
            "discount_amount": "1.00",
            "store_burden": "0.40",
            "supplier_burden": "0.60"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{status}");
}

#[tokio::test]
#[serial]
async fn condition_update_edge_cases_http() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let promotion_id = seed_promotion(&pool).await;
    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    // Buat condition awal.
    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/promotion-conditions",
        Some(json!({
            "promotion_id": promotion_id.to_string(),
            "condition_type": "min_qty",
            "target_type": "product",
            "target_id": null,
            "required_value": "2.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    let id = response["data"]["id"].as_str().expect("id").to_string();

    // Update dengan tipe syarat tidak dikenal -> 422.
    let (status, _) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/promotion-conditions/{id}"),
        Some(json!({
            "promotion_id": promotion_id.to_string(),
            "condition_type": "unknown",
            "target_type": "product",
            "target_id": null,
            "required_value": "2.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Update dengan tipe target tidak dikenal -> 422.
    let (status, _) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/promotion-conditions/{id}"),
        Some(json!({
            "promotion_id": promotion_id.to_string(),
            "condition_type": "min_qty",
            "target_type": "unknown",
            "target_id": null,
            "required_value": "2.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Update dengan nilai negatif -> 422.
    let (status, _) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/promotion-conditions/{id}"),
        Some(json!({
            "promotion_id": promotion_id.to_string(),
            "condition_type": "min_qty",
            "target_type": "product",
            "target_id": null,
            "required_value": "-1.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Update id tidak ada -> 404.
    let (status, _) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/promotion-conditions/{}", Uuid::now_v7()),
        Some(json!({
            "promotion_id": promotion_id.to_string(),
            "condition_type": "min_qty",
            "target_type": "product",
            "target_id": null,
            "required_value": "2.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Path UUID tidak valid -> 400.
    let (status, _) = send(
        &app,
        "PUT",
        "/api/v1/sales/promotion-conditions/not-a-uuid",
        Some(json!({
            "promotion_id": promotion_id.to_string(),
            "condition_type": "min_qty",
            "target_type": "product",
            "target_id": null,
            "required_value": "2.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
#[serial]
async fn reward_update_edge_cases_http() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let promotion_id = seed_promotion(&pool).await;
    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let (status, response) = send(
        &app,
        "POST",
        "/api/v1/sales/promotion-rewards",
        Some(json!({
            "promotion_id": promotion_id.to_string(),
            "reward_type": "discount_fixed",
            "target_type": "product",
            "target_id": null,
            "reward_value": "5000.00",
            "max_discount_amount": null,
            "limit_per_customer": null
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    let id = response["data"]["id"].as_str().expect("id").to_string();

    // reward_type tidak dikenal -> 422.
    let (status, _) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/promotion-rewards/{id}"),
        Some(json!({
            "promotion_id": promotion_id.to_string(),
            "reward_type": "unknown",
            "target_type": "product",
            "target_id": null,
            "reward_value": "5.00",
            "max_discount_amount": null,
            "limit_per_customer": null
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // target_type tidak dikenal -> 422.
    let (status, _) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/promotion-rewards/{id}"),
        Some(json!({
            "promotion_id": promotion_id.to_string(),
            "reward_type": "discount_fixed",
            "target_type": "unknown",
            "target_id": null,
            "reward_value": "5.00",
            "max_discount_amount": null,
            "limit_per_customer": null
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // reward_value negatif -> 422.
    let (status, _) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/promotion-rewards/{id}"),
        Some(json!({
            "promotion_id": promotion_id.to_string(),
            "reward_type": "discount_fixed",
            "target_type": "product",
            "target_id": null,
            "reward_value": "-1.00",
            "max_discount_amount": null,
            "limit_per_customer": null
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // max_discount_amount negatif -> 422.
    let (status, _) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/promotion-rewards/{id}"),
        Some(json!({
            "promotion_id": promotion_id.to_string(),
            "reward_type": "discount_fixed",
            "target_type": "product",
            "target_id": null,
            "reward_value": "5.00",
            "max_discount_amount": "-1.00",
            "limit_per_customer": null
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // limit_per_customer negatif -> 422.
    let (status, _) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/promotion-rewards/{id}"),
        Some(json!({
            "promotion_id": promotion_id.to_string(),
            "reward_type": "discount_fixed",
            "target_type": "product",
            "target_id": null,
            "reward_value": "5.00",
            "max_discount_amount": null,
            "limit_per_customer": -1
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // id tidak ada -> 404.
    let (status, _) = send(
        &app,
        "PUT",
        &format!("/api/v1/sales/promotion-rewards/{}", Uuid::now_v7()),
        Some(json!({
            "promotion_id": promotion_id.to_string(),
            "reward_type": "discount_fixed",
            "target_type": "product",
            "target_id": null,
            "reward_value": "5.00",
            "max_discount_amount": null,
            "limit_per_customer": null
        })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // path UUID tidak valid -> 400.
    let (status, _) = send(
        &app,
        "PUT",
        "/api/v1/sales/promotion-rewards/not-a-uuid",
        Some(json!({
            "promotion_id": promotion_id.to_string(),
            "reward_type": "discount_fixed",
            "target_type": "product",
            "target_id": null,
            "reward_value": "5.00",
            "max_discount_amount": null,
            "limit_per_customer": null
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
#[serial]
async fn invalid_uuid_and_unknown_enum_http() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    // Invalid UUID in path.
    let (status, _) = send(
        &app,
        "GET",
        "/api/v1/sales/promotion-conditions/not-a-uuid",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Invalid UUID in request body.
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/sales/promotion-conditions",
        Some(json!({
            "promotion_id": "not-a-uuid",
            "condition_type": "min_qty",
            "target_type": "product",
            "target_id": null,
            "required_value": "1.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Unknown enum values.
    let promotion_id = seed_promotion(&pool).await;
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/sales/promotion-conditions",
        Some(json!({
            "promotion_id": promotion_id.to_string(),
            "condition_type": "unknown_condition",
            "target_type": "product",
            "target_id": null,
            "required_value": "1.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/sales/promotion-rewards",
        Some(json!({
            "promotion_id": promotion_id.to_string(),
            "reward_type": "unknown_reward",
            "target_type": "product",
            "target_id": null,
            "reward_value": "1.00",
            "max_discount_amount": null,
            "limit_per_customer": null
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
#[serial]
async fn foreign_key_violations_http() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let promotion_id = seed_promotion(&pool).await;
    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    // Non-existent promotion.
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/sales/promotion-conditions",
        Some(json!({
            "promotion_id": Uuid::now_v7().to_string(),
            "condition_type": "min_qty",
            "target_type": "product",
            "target_id": null,
            "required_value": "1.00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Non-existent product.
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/sales/promotion-target-items",
        Some(json!({
            "promotion_id": promotion_id.to_string(),
            "product_id": Uuid::now_v7().to_string(),
            "is_condition": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Non-existent promotion, customer, and product in usage log.
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/sales/promotion-usage-logs",
        Some(json!({
            "promotion_id": Uuid::now_v7().to_string(),
            "customer_id": Uuid::now_v7().to_string(),
            "product_id": Uuid::now_v7().to_string(),
            "usage_date": "2026-01-01",
            "qty_used": 1
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Non-existent invoice item and promotion in sales item promotion.
    let (status, _) = send(
        &app,
        "POST",
        "/api/v1/sales/sales-item-promotions",
        Some(json!({
            "pos_invoice_item_id": Uuid::now_v7().to_string(),
            "promotion_id": Uuid::now_v7().to_string(),
            "discount_amount": "1.00",
            "store_burden": "0.40",
            "supplier_burden": "0.60"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}
