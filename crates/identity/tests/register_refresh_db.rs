//! Test integrasi pendaftaran dan refresh terhadap MySQL lokal `noto_test`.
//!
//! Memakai prefix email `reg-` agar tidak bentrok dengan test integrasi lain,
//! dan membersihkan barisnya sendiri sebelum maupun sesudah berjalan.

use identity::{
    cqrs::commands::{
        refresh::{RefreshCommand, RefreshHandler},
        register::{RegisterCommand, RegisterHandler},
    },
    infrastructure::repositories::{
        session_repository::SqlxSessionRepository, user_repository::SqlxUserRepository,
    },
    ports::{session_repository::SessionRepository, user_repository::UserRepository},
};
use serial_test::serial;
use shared::{error::AppError, token::hash_token};
use sqlx::MySqlPool;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";
const SECRET: &str = "rahasia-uji-minimal-32-karakter-ya";

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL)
        .await
        .expect("database noto_test harus bisa diakses")
}

async fn reset(pool: &MySqlPool) {
    sqlx::query(
        "DELETE FROM user_sessions WHERE user_id IN \
         (SELECT id FROM users WHERE email LIKE 'reg-%')",
    )
    .execute(pool)
    .await
    .expect("hapus sesi uji sukses");

    sqlx::query("DELETE FROM users WHERE email LIKE 'reg-%'")
        .execute(pool)
        .await
        .expect("hapus user uji sukses");
}

#[tokio::test]
#[serial]
async fn register_menyimpan_user_aktif_dan_sesi() {
    let pool = test_pool().await;
    reset(&pool).await;

    let users = SqlxUserRepository::new(pool.clone());
    let sessions = SqlxSessionRepository::new(pool.clone());
    let email = format!("reg-{}@contoh.com", uuid::Uuid::now_v7());

    let hasil = RegisterHandler::new(&users, &sessions)
        .handle(
            RegisterCommand {
                email: email.clone(),
                password: "rahasia123".into(),
                full_name: Some("  Budi  ".into()),
                store_id: None,
            },
            SECRET,
            3600,
        )
        .await
        .expect("pendaftaran harus sukses");

    let tersimpan = users
        .find_by_email(&email)
        .await
        .expect("select user sukses")
        .expect("user harus tersimpan");
    assert_eq!(tersimpan.id, hasil.user.id);
    assert_eq!(tersimpan.full_name.as_deref(), Some("Budi"));
    assert!(tersimpan.is_active);
    assert_ne!(tersimpan.password_hash, "rahasia123");

    let sesi = sessions
        .find_by_token_hash(&hash_token(&hasil.token))
        .await
        .expect("select sesi sukses")
        .expect("sesi harus ada");
    assert!(sesi.revoked_at.is_none());
    assert_eq!(sesi.user_id, hasil.user.id);

    let duplikat = RegisterHandler::new(&users, &sessions)
        .handle(
            RegisterCommand {
                email: email.to_uppercase(),
                password: "rahasia123".into(),
                full_name: None,
                store_id: None,
            },
            SECRET,
            3600,
        )
        .await
        .expect_err("email sama harus ditolak");
    assert!(matches!(duplikat, AppError::Conflict(_)));

    reset(&pool).await;
}

#[tokio::test]
#[serial]
async fn refresh_memutar_token_dan_mencabut_sesi_lama() {
    let pool = test_pool().await;
    reset(&pool).await;

    let users = SqlxUserRepository::new(pool.clone());
    let sessions = SqlxSessionRepository::new(pool.clone());

    let awal = RegisterHandler::new(&users, &sessions)
        .handle(
            RegisterCommand {
                email: format!("reg-{}@contoh.com", uuid::Uuid::now_v7()),
                password: "rahasia123".into(),
                full_name: None,
                store_id: None,
            },
            SECRET,
            3600,
        )
        .await
        .expect("pendaftaran harus sukses");

    let hasil = RefreshHandler::new(&users, &sessions)
        .handle(
            RefreshCommand {
                token: awal.token.clone(),
            },
            SECRET,
            3600,
        )
        .await
        .expect("refresh harus sukses");

    assert_ne!(hasil.token, awal.token);

    let lama = sessions
        .find_by_token_hash(&hash_token(&awal.token))
        .await
        .expect("select sesi sukses")
        .expect("sesi lama harus tetap ada");
    assert!(lama.revoked_at.is_some(), "sesi lama harus dicabut");

    let baru = sessions
        .find_by_token_hash(&hash_token(&hasil.token))
        .await
        .expect("select sesi sukses")
        .expect("sesi baru harus ada");
    assert!(baru.revoked_at.is_none());

    let ulang = RefreshHandler::new(&users, &sessions)
        .handle(
            RefreshCommand {
                token: awal.token.clone(),
            },
            SECRET,
            3600,
        )
        .await
        .expect_err("token lama tidak boleh dipakai lagi");
    assert!(matches!(ulang, AppError::Unauthorized(_)));

    reset(&pool).await;
}
