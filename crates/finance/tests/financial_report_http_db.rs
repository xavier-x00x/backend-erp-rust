use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use finance::presentation::routes::router;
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
    for q in [
        "DELETE FROM journal_entry_lines",
        "DELETE FROM journal_entries",
        "DELETE FROM chart_of_accounts",
    ] {
        sqlx::query(q).execute(&mut *conn).await.expect("reset");
    }
    drop(conn);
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
async fn financial_report_numbers() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let cash_id = uuid::Uuid::now_v7().to_string();
    let revenue_id = uuid::Uuid::now_v7().to_string();
    let expense_id = uuid::Uuid::now_v7().to_string();
    let equity_id = uuid::Uuid::now_v7().to_string();
    let je_id = uuid::Uuid::now_v7().to_string();
    let line1 = uuid::Uuid::now_v7().to_string();
    let line2 = uuid::Uuid::now_v7().to_string();
    let line3 = uuid::Uuid::now_v7().to_string();
    let line4 = uuid::Uuid::now_v7().to_string();

    let mut conn = pool.acquire().await.expect("conn");
    for (id, code, name, typ) in [
        (&cash_id, "1000", "Cash", "ASSET"),
        (&revenue_id, "4000", "Revenue", "REVENUE"),
        (&expense_id, "5000", "Expense", "EXPENSE"),
        (&equity_id, "3000", "Equity", "EQUITY"),
    ] {
        sqlx::query("INSERT INTO chart_of_accounts (id, code, name, type, is_active) VALUES (?, ?, ?, ?, ?)")
            .bind(id).bind(code).bind(name).bind(typ).bind(true)
            .execute(&mut *conn).await.unwrap();
    }
    sqlx::query("INSERT INTO journal_entries (id, reference_number, entry_date, posted, posted_at) VALUES (?, ?, ?, ?, NOW())")
        .bind(&je_id).bind("JE/1").bind("2026-01-15").bind(true)
        .execute(&mut *conn).await.unwrap();
    // debit cash 100, credit revenue 100
    sqlx::query("INSERT INTO journal_entry_lines (id, journal_entry_id, account_id, debit, credit, line_order) VALUES (?, ?, ?, ?, ?, ?)")
        .bind(&line1).bind(&je_id).bind(&cash_id).bind(100.0).bind(0.0).bind(0)
        .execute(&mut *conn).await.unwrap();
    sqlx::query("INSERT INTO journal_entry_lines (id, journal_entry_id, account_id, debit, credit, line_order) VALUES (?, ?, ?, ?, ?, ?)")
        .bind(&line2).bind(&je_id).bind(&revenue_id).bind(0.0).bind(100.0).bind(1)
        .execute(&mut *conn).await.unwrap();
    // debit expense 30, credit cash 30
    sqlx::query("INSERT INTO journal_entry_lines (id, journal_entry_id, account_id, debit, credit, line_order) VALUES (?, ?, ?, ?, ?, ?)")
        .bind(&line3).bind(&je_id).bind(&expense_id).bind(30.0).bind(0.0).bind(2)
        .execute(&mut *conn).await.unwrap();
    sqlx::query("INSERT INTO journal_entry_lines (id, journal_entry_id, account_id, debit, credit, line_order) VALUES (?, ?, ?, ?, ?, ?)")
        .bind(&line4).bind(&je_id).bind(&cash_id).bind(0.0).bind(30.0).bind(3)
        .execute(&mut *conn).await.unwrap();
    drop(conn);

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    // Trial balance
    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/finance/reports/trial-balance?start_date=2026-01-01&end_date=2026-01-31")
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["data"]["total_debit"], "130.00");
    assert_eq!(json["data"]["total_credit"], "130.00");

    // Profit and loss
    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/finance/reports/profit-and-loss?start_date=2026-01-01&end_date=2026-01-31")
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["data"]["net_profit"], "70.00");

    // Balance sheet
    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/finance/reports/balance-sheet?as_of_date=2026-01-31")
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["data"]["total_assets"], "70.00");
    assert_eq!(json["data"]["current_period_net_income"], "70.00");
    assert_eq!(json["data"]["total_equity"], "70.00");
    assert_eq!(json["data"]["is_balanced"], true);
}
