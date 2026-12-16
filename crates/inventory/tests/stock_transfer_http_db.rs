use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use bigdecimal::BigDecimal;
use inventory::presentation::routes::router;
use serde_json::json;
use serial_test::serial;
use shared::{config::Config, state::AppState};
use sqlx::MySqlPool;
use tower::ServiceExt;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL).await.expect("db")
}

async fn reset_all(pool: &MySqlPool) {
    let mut conn = pool.acquire().await.expect("conn");
    sqlx::query("SET FOREIGN_KEY_CHECKS = 0")
        .execute(&mut *conn)
        .await
        .expect("matikan FK");
    sqlx::query("DELETE FROM stock_transfer_plannings")
        .execute(&mut *conn)
        .await
        .expect("reset stp");
    sqlx::query("DELETE FROM stock_transfer_items")
        .execute(&mut *conn)
        .await
        .expect("reset sti");
    sqlx::query("DELETE FROM stock_transfers")
        .execute(&mut *conn)
        .await
        .expect("reset st");
    sqlx::query("DELETE FROM number_sequences")
        .execute(&mut *conn)
        .await
        .expect("reset ns");
    sqlx::query("DELETE FROM store_product_assortments")
        .execute(&mut *conn)
        .await
        .expect("reset spa");
    sqlx::query("DELETE FROM inventory_stocks")
        .execute(&mut *conn)
        .await
        .expect("reset is");
    sqlx::query("DELETE FROM warehouses")
        .execute(&mut *conn)
        .await
        .expect("reset wh");
    sqlx::query("DELETE FROM stores")
        .execute(&mut *conn)
        .await
        .expect("reset store");
    sqlx::query("DELETE FROM product_compositions")
        .execute(&mut *conn)
        .await
        .expect("reset bom");
    sqlx::query("DELETE FROM products")
        .execute(&mut *conn)
        .await
        .expect("reset product");
    sqlx::query("DELETE FROM uoms")
        .execute(&mut *conn)
        .await
        .expect("reset uom");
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

struct Seeded {
    from_wh: String,
    to_wh: String,
    product_id: String,
    uom_id: String,
}

async fn seed_base(pool: &MySqlPool, with_stock: bool) -> Seeded {
    let store_id = uuid::Uuid::now_v7().to_string();
    let from_wh = uuid::Uuid::now_v7().to_string();
    let to_wh = uuid::Uuid::now_v7().to_string();
    let product_id = uuid::Uuid::now_v7().to_string();
    let uom_id = uuid::Uuid::now_v7().to_string();
    let mut conn = pool.acquire().await.expect("conn");
    sqlx::query("INSERT INTO stores (id, code, name, is_active) VALUES (?, ?, ?, ?)")
        .bind(&store_id)
        .bind("S1")
        .bind("Store 1")
        .bind(true)
        .execute(&mut *conn)
        .await
        .unwrap();
    for (id, code) in [(&from_wh, "W1"), (&to_wh, "W2")] {
        sqlx::query(
            "INSERT INTO warehouses (id, store_id, code, name, is_active) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(&store_id)
        .bind(code)
        .bind(code)
        .bind(true)
        .execute(&mut *conn)
        .await
        .unwrap();
    }
    sqlx::query("INSERT INTO uoms (id, code, name) VALUES (?, ?, ?)")
        .bind(&uom_id)
        .bind("PCS")
        .bind("Pieces")
        .execute(&mut *conn)
        .await
        .unwrap();
    sqlx::query("INSERT INTO products (id, sku, name, price) VALUES (?, ?, ?, ?)")
        .bind(&product_id)
        .bind("P1")
        .bind("Product 1")
        .bind(10.0)
        .execute(&mut *conn)
        .await
        .unwrap();
    if with_stock {
        let stock_id = uuid::Uuid::now_v7().to_string();
        sqlx::query(
            "INSERT INTO inventory_stocks (id, warehouse_id, product_id, quantity, average_buy_price) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&stock_id)
        .bind(&from_wh)
        .bind(&product_id)
        .bind(10)
        .bind("5.00")
        .execute(&mut *conn)
        .await
        .unwrap();
    }
    drop(conn);
    Seeded {
        from_wh,
        to_wh,
        product_id,
        uom_id,
    }
}

fn transfer_body(from_wh: &str, to_wh: &str, product_id: &str, uom_id: &str) -> serde_json::Value {
    json!({
        "from_warehouse_id": from_wh,
        "to_warehouse_id": to_wh,
        "transfer_date": "2026-01-01T00:00:00Z",
        "items": [{
            "product_id": product_id,
            "product_name": "Product 1",
            "uom_id": uom_id,
            "uom_code": "PCS",
            "qty_requested": 5,
            "qty_sent": 0
        }]
    })
}

#[tokio::test]
#[serial]
async fn stock_transfer_create_ship_receive() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let Seeded {
        from_wh,
        to_wh,
        product_id,
        uom_id,
    } = seed_base(&pool, true).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/inventory/stock-transfers")
        .header("content-type", "application/json")
        .body(Body::from(
            transfer_body(&from_wh, &to_wh, &product_id, &uom_id).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let transfer_id = json["data"]["id"].as_str().unwrap().to_string();

    let req = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/inventory/stock-transfers/{}/ship",
            transfer_id
        ))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"items": [{"product_id": product_id, "qty_sent": 5}]}).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let req = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/inventory/stock-transfers/{}/receive",
            transfer_id
        ))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"items": [{"product_id": product_id, "qty_received": 5}]}).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let mut conn = pool.acquire().await.expect("conn");
    let from_qty: BigDecimal = sqlx::query_scalar(
        "SELECT quantity FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
    )
    .bind(&from_wh)
    .bind(&product_id)
    .fetch_one(&mut *conn)
    .await
    .unwrap();
    let to_qty: BigDecimal = sqlx::query_scalar(
        "SELECT quantity FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
    )
    .bind(&to_wh)
    .bind(&product_id)
    .fetch_one(&mut *conn)
    .await
    .unwrap();
    assert_eq!(from_qty, BigDecimal::from(5));
    assert_eq!(to_qty, BigDecimal::from(5));
}

#[tokio::test]
#[serial]
async fn stock_transfer_cancel_restores_stock() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let Seeded {
        from_wh,
        to_wh,
        product_id,
        uom_id,
    } = seed_base(&pool, true).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/inventory/stock-transfers")
        .header("content-type", "application/json")
        .body(Body::from(
            transfer_body(&from_wh, &to_wh, &product_id, &uom_id).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let transfer_id = json["data"]["id"].as_str().unwrap().to_string();

    let req = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/inventory/stock-transfers/{}/ship",
            transfer_id
        ))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"items": [{"product_id": product_id, "qty_sent": 5}]}).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let req = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/inventory/stock-transfers/{}/cancel",
            transfer_id
        ))
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);

    let mut conn = pool.acquire().await.expect("conn");
    let from_qty: BigDecimal = sqlx::query_scalar(
        "SELECT quantity FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
    )
    .bind(&from_wh)
    .bind(&product_id)
    .fetch_one(&mut *conn)
    .await
    .unwrap();
    assert_eq!(from_qty, BigDecimal::from(10));
}

#[tokio::test]
#[serial]
async fn stock_transfer_create_return() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let Seeded {
        from_wh,
        to_wh,
        product_id,
        uom_id,
    } = seed_base(&pool, false).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/inventory/stock-transfers")
        .header("content-type", "application/json")
        .body(Body::from(
            transfer_body(&from_wh, &to_wh, &product_id, &uom_id).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let transfer_id = json["data"]["id"].as_str().unwrap().to_string();

    let req = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/inventory/stock-transfers/{}/create-return",
            transfer_id
        ))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "transfer_type": "RETURN_DAMAGED",
                "notes": "retur uji",
                "items": [{"product_id": product_id, "qty_return": 2}]
            })
            .to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["data"]["status"], "DRAFT");
    assert_eq!(json["data"]["transfer_type"], "RETURN_DAMAGED");
    let tn = json["data"]["transfer_number"].as_str().unwrap();
    assert!(tn.starts_with("SJR/"), "transfer_number harus SJR: {}", tn);
    assert_eq!(json["data"]["from_warehouse_id"], to_wh);
    assert_eq!(json["data"]["to_warehouse_id"], from_wh);
    let items = json["data"]["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["qty_requested"], "2");
}

#[tokio::test]
#[serial]
async fn stock_transfer_receive_auto_return() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let Seeded {
        from_wh,
        to_wh,
        product_id,
        uom_id,
    } = seed_base(&pool, true).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/inventory/stock-transfers")
        .header("content-type", "application/json")
        .body(Body::from(
            transfer_body(&from_wh, &to_wh, &product_id, &uom_id).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let transfer_id = json["data"]["id"].as_str().unwrap().to_string();

    let req = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/inventory/stock-transfers/{}/ship",
            transfer_id
        ))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"items": [{"product_id": product_id, "qty_sent": 5}]}).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let req = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/inventory/stock-transfers/{}/receive",
            transfer_id
        ))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"items": [{"product_id": product_id, "qty_received": 3, "qty_damaged": 2}]})
                .to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["data"]["transfer"]["status"], "RECEIVED");
    assert_eq!(
        json["data"]["return_transfer"]["transfer_type"],
        "RETURN_DIRECT_REJECT"
    );
    assert_eq!(json["data"]["return_transfer"]["status"], "SHIPPED");

    let mut conn = pool.acquire().await.expect("conn");
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM stock_transfers WHERE parent_transfer_id = ? AND transfer_type = ?",
    )
    .bind(&transfer_id)
    .bind("RETURN_DIRECT_REJECT")
    .fetch_one(&mut *conn)
    .await
    .unwrap();
    assert_eq!(count, 1);
    let (status, tn): (String, String) = sqlx::query_as(
        "SELECT status, transfer_number FROM stock_transfers WHERE parent_transfer_id = ? AND transfer_type = ?",
    )
    .bind(&transfer_id)
    .bind("RETURN_DIRECT_REJECT")
    .fetch_one(&mut *conn)
    .await
    .unwrap();
    assert_eq!(status, "SHIPPED");
    assert!(
        tn.starts_with("SJR/"),
        "auto-return number harus SJR: {}",
        tn
    );
    let from_qty: BigDecimal = sqlx::query_scalar(
        "SELECT quantity FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
    )
    .bind(&from_wh)
    .bind(&product_id)
    .fetch_one(&mut *conn)
    .await
    .unwrap();
    let to_qty: BigDecimal = sqlx::query_scalar(
        "SELECT quantity FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
    )
    .bind(&to_wh)
    .bind(&product_id)
    .fetch_one(&mut *conn)
    .await
    .unwrap();
    assert_eq!(from_qty, BigDecimal::from(5));
    assert_eq!(to_qty, BigDecimal::from(3));
}

#[tokio::test]
#[serial]
async fn stock_transfer_planning_calculate_and_pending_ok() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let store_id = uuid::Uuid::now_v7().to_string();
    let dest_wh = uuid::Uuid::now_v7().to_string();
    let src_wh = uuid::Uuid::now_v7().to_string();
    let product_id = uuid::Uuid::now_v7().to_string();
    let uom_id = uuid::Uuid::now_v7().to_string();
    let mut conn = pool.acquire().await.unwrap();
    sqlx::query("INSERT INTO stores (id, code, name, is_active) VALUES (?, ?, ?, ?)")
        .bind(&store_id)
        .bind("S1")
        .bind("Store 1")
        .bind(true)
        .execute(&mut *conn)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO warehouses (id, store_id, code, name, is_active) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&dest_wh)
    .bind(&store_id)
    .bind("W1")
    .bind("W1")
    .bind(true)
    .execute(&mut *conn)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO warehouses (id, store_id, code, name, is_active) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&src_wh)
    .bind(Option::<String>::None)
    .bind("DC1")
    .bind("DC1")
    .bind(true)
    .execute(&mut *conn)
    .await
    .unwrap();
    sqlx::query("INSERT INTO uoms (id, code, name) VALUES (?, ?, ?)")
        .bind(&uom_id)
        .bind("PCS")
        .bind("Pieces")
        .execute(&mut *conn)
        .await
        .unwrap();
    sqlx::query("INSERT INTO products (id, sku, name, price, is_active) VALUES (?, ?, ?, ?, ?)")
        .bind(&product_id)
        .bind("P1")
        .bind("Product 1")
        .bind(10.0)
        .bind(true)
        .execute(&mut *conn)
        .await
        .unwrap();
    let component_id = uuid::Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO products (id, sku, name, price, is_active) VALUES (?, ?, ?, ?, ?)")
        .bind(&component_id)
        .bind("P1-C")
        .bind("Component 1")
        .bind(5.0)
        .bind(true)
        .execute(&mut *conn)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO product_compositions \
         (id, parent_product_id, component_product_id, quantity, scrap_percentage, uom_id) \
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(uuid::Uuid::now_v7().to_string())
    .bind(&product_id)
    .bind(&component_id)
    .bind("1.00")
    .bind("0.00")
    .bind(&uom_id)
    .execute(&mut *conn)
    .await
    .unwrap();
    for (wh, qty) in [(&dest_wh, 0), (&src_wh, 5)] {
        let stock_id = uuid::Uuid::now_v7().to_string();
        sqlx::query(
            "INSERT INTO inventory_stocks (id, warehouse_id, product_id, quantity, average_buy_price) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&stock_id)
        .bind(wh)
        .bind(&product_id)
        .bind(qty)
        .bind("5.00")
        .execute(&mut *conn)
        .await
        .unwrap();
    }
    drop(conn);

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state);

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/inventory/stock-transfer-plans/calculate")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"store_id": store_id, "force_recal": true}).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let req = Request::builder()
        .method("GET")
        .uri(format!(
            "/api/v1/inventory/stock-transfer-plans/pending?store_id={}",
            store_id
        ))
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let items = value["data"].as_array().unwrap();
    assert!(!items.is_empty());
    assert_eq!(items[0]["has_bom"], true);
}

// Kolom kuantitas surat jalan `DECIMAL(10,2)`, jadi nilai pecahan harus utuh.
#[tokio::test]
#[serial]
async fn stock_transfer_keeps_fractional_quantities() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let Seeded {
        from_wh,
        to_wh,
        product_id,
        uom_id,
    } = seed_base(&pool, true).await;

    sqlx::query(
        "UPDATE inventory_stocks SET quantity = '10.500' WHERE warehouse_id = ? AND product_id = ?",
    )
    .bind(&from_wh)
    .bind(&product_id)
    .execute(&pool)
    .await
    .unwrap();

    let app = router().with_state(AppState::new(pool.clone(), config()));
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/inventory/stock-transfers")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "from_warehouse_id": from_wh,
                "to_warehouse_id": to_wh,
                "transfer_date": "2026-01-01T00:00:00Z",
                "items": [{
                    "product_id": product_id,
                    "product_name": "Product 1",
                    "uom_id": uom_id,
                    "uom_code": "PCS",
                    "qty_requested": 1.5,
                    "qty_sent": 0
                }]
            })
            .to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let transfer_id = json["data"]["id"].as_str().unwrap().to_string();

    let req = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/inventory/stock-transfers/{}/ship",
            transfer_id
        ))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"items": [{"product_id": product_id, "qty_sent": 1.5}]}).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let req = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/inventory/stock-transfers/{}/receive",
            transfer_id
        ))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"items": [{"product_id": product_id, "qty_received": 1.25}]}).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let from_qty: BigDecimal = sqlx::query_scalar(
        "SELECT quantity FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
    )
    .bind(&from_wh)
    .bind(&product_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let to_qty: BigDecimal = sqlx::query_scalar(
        "SELECT quantity FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
    )
    .bind(&to_wh)
    .bind(&product_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(from_qty, "9".parse::<BigDecimal>().unwrap());
    assert_eq!(to_qty, "1.25".parse::<BigDecimal>().unwrap());

    let lost: BigDecimal =
        sqlx::query_scalar("SELECT qty_lost FROM stock_transfer_items WHERE transfer_id = ?")
            .bind(&transfer_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(lost, "0.25".parse::<BigDecimal>().unwrap());
}

// Go menolak penerimaan tanpa item (validasi `required,min=1`).
#[tokio::test]
#[serial]
async fn stock_transfer_receive_requires_items() {
    let pool = test_pool().await;
    reset_all(&pool).await;
    let Seeded {
        from_wh,
        to_wh,
        product_id,
        uom_id,
    } = seed_base(&pool, true).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/inventory/stock-transfers")
        .header("content-type", "application/json")
        .body(Body::from(
            transfer_body(&from_wh, &to_wh, &product_id, &uom_id).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let transfer_id = json["data"]["id"].as_str().unwrap().to_string();

    let req = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/inventory/stock-transfers/{}/ship",
            transfer_id
        ))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"items": [{"product_id": product_id, "qty_sent": 5}]}).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let req = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/inventory/stock-transfers/{}/receive",
            transfer_id
        ))
        .header("content-type", "application/json")
        .body(Body::from(json!({"items": []}).to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["errors"][0]["code"], "ERR_VALIDATION", "{json}");

    let status: String = sqlx::query_scalar("SELECT status FROM stock_transfers WHERE id = ?")
        .bind(&transfer_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, "SHIPPED");
}
