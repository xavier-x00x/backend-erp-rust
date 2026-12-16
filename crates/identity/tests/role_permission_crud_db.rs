//! Test HTTP endpoint role, permission, dan user: update dan delete.
//!
//! Memakai `noto_test` dan router identity lengkap dengan middleware auth.
//! Token dibuat untuk user ber-role `admin` agar lolos `PermissionGuard`.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
    middleware as axum_middleware,
};
use identity::{
    domain::user::User,
    infrastructure::repositories::{
        session_repository::SqlxSessionRepository, user_repository::SqlxUserRepository,
    },
    ports::{
        session_repository::{Session, SessionRepository},
        user_repository::UserRepository,
    },
};
use jiff::Timestamp;
use serial_test::serial;
use shared::{
    config::Config,
    jwt,
    middleware::{self, AuthGuard},
    password::hash_password,
    state::AppState,
    token::hash_token,
};
use sqlx::MySqlPool;
use tower::ServiceExt;
use uuid::Uuid;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";
const SECRET: &str = "rahasia-uji-minimal-32-karakter-ya";

fn config() -> Config {
    Config {
        app_port: 0,
        database_url: TEST_DATABASE_URL.to_string(),
        jwt_secret: SECRET.to_string(),
        jwt_expiry_seconds: 3600,
        smtp: None,
    }
}

async fn app() -> (Router, AppState) {
    let pool = MySqlPool::connect(TEST_DATABASE_URL)
        .await
        .expect("database noto_test harus bisa diakses");
    let state = AppState::new(pool, config());

    let app = Router::new()
        .merge(identity::router(&state))
        .route_layer(axum_middleware::from_fn_with_state(
            AuthGuard::new(state.config.clone(), state.pool.clone()),
            middleware::auth,
        ))
        .with_state(state.clone());

    (app, state)
}

/// Membersihkan sisa data test sebelumnya. Hanya baris buatan test ini yang
/// disentuh agar data test modul lain tidak ikut hilang.
async fn bersihkan(pool: &MySqlPool) {
    sqlx::query(
        "DELETE FROM user_sessions WHERE user_id IN \
         (SELECT id FROM users WHERE email LIKE 'uji-%@contoh.com')",
    )
    .execute(pool)
    .await
    .expect("reset user_sessions sukses");
    sqlx::query("DELETE FROM users WHERE email LIKE 'uji-%@contoh.com'")
        .execute(pool)
        .await
        .expect("reset users sukses");
    sqlx::query("DELETE rp FROM role_permissions rp JOIN roles r ON r.id = rp.role_id WHERE r.name LIKE 'uji-%'")
        .execute(pool)
        .await
        .expect("reset role_permissions sukses");
    sqlx::query("DELETE FROM roles WHERE name LIKE 'uji-%'")
        .execute(pool)
        .await
        .expect("reset roles sukses");
    sqlx::query(
        "DELETE FROM role_permissions WHERE permission_id IN \
         (SELECT id FROM permissions WHERE code LIKE 'uji.%' OR name LIKE 'Uji%')",
    )
    .execute(pool)
    .await
    .expect("reset pemetaan permission sukses");
    sqlx::query("DELETE FROM permissions WHERE code LIKE 'uji.%' OR name LIKE 'Uji%'")
        .execute(pool)
        .await
        .expect("reset permissions sukses");
}

/// Membuat user admin + sesi aktif, lalu menerbitkan token.
async fn token_admin(state: &AppState) -> String {
    let hash = hash_password("rahasia123").expect("hash password sukses");
    let user = User::new(
        format!("uji-{}@contoh.com", Uuid::now_v7()),
        hash,
        None,
        Some("admin".to_string()),
    )
    .expect("data user valid");

    SqlxUserRepository::new(state.pool.clone())
        .create(&user)
        .await
        .expect("insert user sukses");

    let token = jwt::issue(user.id, "admin", &state.config.jwt_secret, 60)
        .expect("penerbitan token sukses");

    SqlxSessionRepository::new(state.pool.clone())
        .create(&Session {
            id: Uuid::now_v7(),
            user_id: user.id,
            token_hash: hash_token(&token),
            expires_at: Timestamp::from_second(Timestamp::now().as_second() + 3600)
                .expect("timestamp valid"),
            revoked_at: None,
            created_at: Timestamp::now(),
        })
        .await
        .expect("insert sesi sukses");

    token
}

/// Menyimpan satu user yang memakai `role` sebagai teks, tanpa sesi.
async fn buat_user_dengan_role(state: &AppState, role: &str) {
    let hash = hash_password("rahasia123").expect("hash password sukses");
    let user = User::new(
        format!("uji-pakai-{}@contoh.com", Uuid::now_v7()),
        hash,
        None,
        Some(role.to_string()),
    )
    .expect("data user valid");

    SqlxUserRepository::new(state.pool.clone())
        .create(&user)
        .await
        .expect("insert user sukses");
}

async fn kirim(
    app: &Router,
    method: &str,
    path: &str,
    token: &str,
    body: Option<serde_json::Value>,
) -> (StatusCode, serde_json::Value) {
    let mut request = Request::builder()
        .method(method)
        .uri(path)
        .header(header::AUTHORIZATION, format!("Bearer {token}"));

    let body = match body {
        Some(json) => {
            request = request.header(header::CONTENT_TYPE, "application/json");
            Body::from(json.to_string())
        }
        None => Body::empty(),
    };

    let response = app
        .clone()
        .oneshot(request.body(body).expect("request valid"))
        .await
        .expect("handler berjalan");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 64 * 1024)
        .await
        .expect("body terbaca");
    let json = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);

    (status, json)
}

#[tokio::test]
#[serial]
async fn role_bisa_diupdate_dan_dihapus_lewat_http() {
    let (app, state) = app().await;
    bersihkan(&state.pool).await;
    let token = token_admin(&state).await;

    let nama = format!("uji-role-{}", Uuid::now_v7());
    let (status, body) = kirim(
        &app,
        "POST",
        "/api/v1/identity/roles",
        &token,
        Some(serde_json::json!({ "name": nama })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body: {body}");
    let id = body["data"]["id"].as_str().expect("id ada").to_string();

    let nama_baru = format!("uji-role-baru-{}", Uuid::now_v7());
    let (status, body) = kirim(
        &app,
        "PUT",
        &format!("/api/v1/identity/roles/{id}"),
        &token,
        Some(serde_json::json!({ "name": nama_baru, "description": "pengawas" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert_eq!(body["data"]["name"], nama_baru.as_str());
    assert_eq!(body["data"]["description"], "pengawas");

    // Nama role lain tidak boleh dipakai.
    let nama_lain = format!("uji-role-lain-{}", Uuid::now_v7());
    let (status, body) = kirim(
        &app,
        "POST",
        "/api/v1/identity/roles",
        &token,
        Some(serde_json::json!({ "name": nama_lain })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body: {body}");
    let id_lain = body["data"]["id"].as_str().expect("id ada").to_string();

    let (status, _) = kirim(
        &app,
        "PUT",
        &format!("/api/v1/identity/roles/{id}"),
        &token,
        Some(serde_json::json!({ "name": nama_lain })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, _) = kirim(
        &app,
        "DELETE",
        &format!("/api/v1/identity/roles/{id_lain}"),
        &token,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _) = kirim(
        &app,
        "DELETE",
        &format!("/api/v1/identity/roles/{id}"),
        &token,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, body) = kirim(&app, "GET", "/api/v1/identity/roles", &token, None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        !body["data"]
            .as_array()
            .expect("data array")
            .iter()
            .any(|role| role["id"] == id.as_str()),
        "role terhapus tidak boleh muncul lagi"
    );

    // Hapus ulang idempoten: role sudah tidak aktif, tetapi tetap 204.
    let (status, _) = kirim(
        &app,
        "DELETE",
        &format!("/api/v1/identity/roles/{id}"),
        &token,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // Update role terhapus tetap 404 karena datanya sudah tidak ada.
    let (status, _) = kirim(
        &app,
        "PUT",
        &format!("/api/v1/identity/roles/{id}"),
        &token,
        Some(serde_json::json!({ "name": format!("uji-hapus-{}", Uuid::now_v7()) })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // ID yang tidak pernah ada tetap 404.
    let (status, _) = kirim(
        &app,
        "DELETE",
        &format!("/api/v1/identity/roles/{}", Uuid::now_v7()),
        &token,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
#[serial]
async fn role_yang_masih_dipakai_user_tidak_bisa_dihapus() {
    let (app, state) = app().await;
    bersihkan(&state.pool).await;
    let token = token_admin(&state).await;

    let nama = format!("uji-dipakai-{}", Uuid::now_v7());
    let (status, body) = kirim(
        &app,
        "POST",
        "/api/v1/identity/roles",
        &token,
        Some(serde_json::json!({ "name": nama })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body: {body}");
    let id = body["data"]["id"].as_str().expect("id ada").to_string();

    buat_user_dengan_role(&state, &nama).await;

    let (status, _) = kirim(
        &app,
        "DELETE",
        &format!("/api/v1/identity/roles/{id}"),
        &token,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
}

#[tokio::test]
#[serial]
async fn rename_role_yang_masih_dipakai_user_ditolak() {
    let (app, state) = app().await;
    bersihkan(&state.pool).await;
    let token = token_admin(&state).await;

    let nama = format!("uji-rename-{}", Uuid::now_v7());
    let (status, body) = kirim(
        &app,
        "POST",
        "/api/v1/identity/roles",
        &token,
        Some(serde_json::json!({ "name": nama })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body: {body}");
    let id = body["data"]["id"].as_str().expect("id ada").to_string();

    buat_user_dengan_role(&state, &nama).await;

    // Ganti nama ditolak karena user masih menyimpan nama lama sebagai teks.
    let nama_baru = format!("uji-baru-{}", Uuid::now_v7());
    let (status, body) = kirim(
        &app,
        "PUT",
        &format!("/api/v1/identity/roles/{id}"),
        &token,
        Some(serde_json::json!({ "name": nama_baru })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "body: {body}");

    // Deskripsi tetap boleh berubah selama namanya tidak diganti.
    let (status, body) = kirim(
        &app,
        "PUT",
        &format!("/api/v1/identity/roles/{id}"),
        &token,
        Some(serde_json::json!({ "name": nama, "description": "pengawas" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert_eq!(body["data"]["name"], nama.as_str());
    assert_eq!(body["data"]["description"], "pengawas");

    let tersimpan: String = sqlx::query_scalar("SELECT name FROM roles WHERE id = ?")
        .bind(&id)
        .fetch_one(&state.pool)
        .await
        .expect("select role sukses");
    assert_eq!(tersimpan, nama);
}

#[tokio::test]
#[serial]
async fn permission_bisa_diupdate_dan_dihapus_lewat_http() {
    let (app, state) = app().await;
    bersihkan(&state.pool).await;
    let token = token_admin(&state).await;

    let kode = format!("uji.kode.{}", Uuid::now_v7());
    let (status, body) = kirim(
        &app,
        "POST",
        "/api/v1/identity/permissions",
        &token,
        Some(serde_json::json!({ "name": "Uji baca", "code": kode })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body: {body}");
    let id = body["data"]["id"].as_str().expect("id ada").to_string();

    let kode_baru = format!("uji.kode.baru.{}", Uuid::now_v7());
    let (status, body) = kirim(
        &app,
        "PUT",
        &format!("/api/v1/identity/permissions/{id}"),
        &token,
        Some(serde_json::json!({
            "name": "Uji kelola",
            "code": format!(" {} ", kode_baru.to_uppercase()),
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert_eq!(body["data"]["code"], kode_baru.as_str());
    assert_eq!(body["data"]["name"], "Uji kelola");

    let kode_lain = format!("uji.kode.lain.{}", Uuid::now_v7());
    let (status, body) = kirim(
        &app,
        "POST",
        "/api/v1/identity/permissions",
        &token,
        Some(serde_json::json!({ "name": "Uji lain", "code": kode_lain })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body: {body}");
    let id_lain = body["data"]["id"].as_str().expect("id ada").to_string();

    let (status, _) = kirim(
        &app,
        "PUT",
        &format!("/api/v1/identity/permissions/{id}"),
        &token,
        Some(serde_json::json!({ "name": "Uji kelola", "code": kode_lain })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, _) = kirim(
        &app,
        "DELETE",
        &format!("/api/v1/identity/permissions/{id_lain}"),
        &token,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _) = kirim(
        &app,
        "DELETE",
        &format!("/api/v1/identity/permissions/{id}"),
        &token,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, body) = kirim(&app, "GET", "/api/v1/identity/permissions", &token, None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        !body["data"]
            .as_array()
            .expect("data array")
            .iter()
            .any(|permission| permission["id"] == id.as_str()),
        "permission terhapus tidak boleh muncul lagi"
    );

    // Hapus ulang idempoten: permission sudah tidak aktif, tetapi tetap 204.
    let (status, _) = kirim(
        &app,
        "DELETE",
        &format!("/api/v1/identity/permissions/{id}"),
        &token,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // Update permission terhapus tetap 404 karena datanya sudah tidak ada.
    let (status, _) = kirim(
        &app,
        "PUT",
        &format!("/api/v1/identity/permissions/{id}"),
        &token,
        Some(serde_json::json!({
            "name": "Uji hapus",
            "code": format!("uji.hapus.{}", Uuid::now_v7()),
        })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // ID yang tidak pernah ada tetap 404.
    let (status, _) = kirim(
        &app,
        "DELETE",
        &format!("/api/v1/identity/permissions/{}", Uuid::now_v7()),
        &token,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
#[serial]
async fn permission_dengan_data_yang_sama_tetap_ok() {
    let (app, state) = app().await;
    bersihkan(&state.pool).await;
    let token = token_admin(&state).await;

    let kode = format!("uji.sama.{}", Uuid::now_v7());
    let (status, body) = kirim(
        &app,
        "POST",
        "/api/v1/identity/permissions",
        &token,
        Some(serde_json::json!({
            "name": "Uji sama",
            "code": kode,
            "description": "catatan",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body: {body}");
    let id = body["data"]["id"].as_str().expect("id ada").to_string();

    // PUT dengan nilai yang sama tidak mengubah baris, tetapi tetap sukses.
    let (status, body) = kirim(
        &app,
        "PUT",
        &format!("/api/v1/identity/permissions/{id}"),
        &token,
        Some(serde_json::json!({
            "name": "Uji sama",
            "code": kode,
            "description": "catatan",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert_eq!(body["data"]["id"], id.as_str());
    assert_eq!(body["data"]["code"], kode.as_str());
    assert_eq!(body["data"]["description"], "catatan");
}

#[tokio::test]
#[serial]
async fn hapus_permission_mencabut_akses_role() {
    let (app, state) = app().await;
    bersihkan(&state.pool).await;
    let token = token_admin(&state).await;

    let kode = format!("uji.cabut.{}", Uuid::now_v7());
    let (_, body) = kirim(
        &app,
        "POST",
        "/api/v1/identity/permissions",
        &token,
        Some(serde_json::json!({ "name": "Uji cabut", "code": kode })),
    )
    .await;
    let permission_id = body["data"]["id"].as_str().expect("id ada").to_string();

    let (_, body) = kirim(
        &app,
        "POST",
        "/api/v1/identity/roles",
        &token,
        Some(serde_json::json!({ "name": format!("uji-cabut-{}", Uuid::now_v7()) })),
    )
    .await;
    let role_id = body["data"]["id"].as_str().expect("id ada").to_string();

    let (status, _) = kirim(
        &app,
        "PUT",
        &format!("/api/v1/identity/roles/{role_id}/permissions"),
        &token,
        Some(serde_json::json!({ "permission_codes": [kode] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = kirim(
        &app,
        "DELETE",
        &format!("/api/v1/identity/permissions/{permission_id}"),
        &token,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _) = kirim(&app, "GET", "/api/v1/identity/roles", &token, None).await;
    assert_eq!(status, StatusCode::OK);

    let sisa: i64 = sqlx::query_scalar(
        "SELECT CAST(COUNT(*) AS SIGNED) FROM role_permissions WHERE role_id = ?",
    )
    .bind(&role_id)
    .fetch_one(&state.pool)
    .await
    .expect("hitung pemetaan sukses");
    assert_eq!(sisa, 0, "pemetaan permission terhapus harus dibuang");
}

#[tokio::test]
#[serial]
async fn hapus_user_ulang_tetap_204_dan_id_tak_dikenal_404() {
    let (app, state) = app().await;
    bersihkan(&state.pool).await;
    let token = token_admin(&state).await;

    let (status, body) = kirim(
        &app,
        "POST",
        "/api/v1/identity/users",
        &token,
        Some(serde_json::json!({
            "email": format!("uji-hapus-{}@contoh.com", Uuid::now_v7()),
            "password": "rahasia123",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body: {body}");
    let id = body["data"]["id"].as_str().expect("id ada").to_string();

    let (status, _) = kirim(
        &app,
        "DELETE",
        &format!("/api/v1/identity/users/{id}"),
        &token,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // Hapus ulang idempoten: user sudah nonaktif, tetapi tetap 204.
    let (status, _) = kirim(
        &app,
        "DELETE",
        &format!("/api/v1/identity/users/{id}"),
        &token,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let aktif: bool = sqlx::query_scalar("SELECT is_active FROM users WHERE id = ?")
        .bind(&id)
        .fetch_one(&state.pool)
        .await
        .expect("select user sukses");
    assert!(!aktif, "user harus tetap nonaktif");

    // ID yang tidak pernah ada tetap 404.
    let (status, _) = kirim(
        &app,
        "DELETE",
        &format!("/api/v1/identity/users/{}", Uuid::now_v7()),
        &token,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
