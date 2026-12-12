//! Test integrasi alur login terhadap MySQL lokal `noto_test`
//! (`rules.md` 13.2). Siapkan database lebih dulu:
//!
//! ```bash
//! mysql -h 127.0.0.1 -P 3306 -u root --skip-password -e \
//!   "CREATE DATABASE IF NOT EXISTS noto_test CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci;"
//! mysql -h 127.0.0.1 -P 3306 -u root --skip-password noto_test < migrations/0001_create_tables.sql
//! mysql -h 127.0.0.1 -P 3306 -u root --skip-password noto_test < migrations/0003_add_unique_indexes.sql
//! ```

use identity::{
    cqrs::commands::{
        login::{LoginCommand, LoginHandler},
        logout::{LogoutCommand, LogoutHandler},
    },
    domain::user::User,
    infrastructure::repositories::{
        session_repository::SqlxSessionRepository, user_repository::SqlxUserRepository,
    },
    ports::{session_repository::SessionRepository, user_repository::UserRepository},
};
use serial_test::serial;
use shared::{error::AppError, password::hash_password, token::hash_token};
use sqlx::MySqlPool;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";
const SECRET: &str = "rahasia-uji-minimal-32-karakter-ya";

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL)
        .await
        .expect("database noto_test harus bisa diakses")
}

// Baris user lain tidak disentuh agar test modul lain tetap utuh.
async fn reset_users(pool: &MySqlPool) {
    // Sesi lebih dulu karena foreign key ke users.
    sqlx::query(
        "DELETE FROM user_sessions WHERE user_id IN (SELECT id FROM users \
         WHERE email IN ('budi@contoh.com', 'nonaktif@contoh.com', 'purge@contoh.com'))",
    )
    .execute(pool)
    .await
    .expect("reset user_sessions sukses");
    sqlx::query(
        "DELETE FROM users WHERE email IN \
         ('budi@contoh.com', 'nonaktif@contoh.com', 'purge@contoh.com')",
    )
    .execute(pool)
    .await
    .expect("reset users sukses");
}

async fn seed_user(pool: &MySqlPool, email: &str, password: &str, active: bool) -> User {
    let hash = hash_password(password).expect("hash password sukses");
    let mut user =
        User::new(email, hash, Some("Budi".into()), Some("kasir".into())).expect("data user valid");
    if !active {
        user.deactivate();
    }

    SqlxUserRepository::new(pool.clone())
        .create(&user)
        .await
        .expect("insert user sukses");

    user
}

#[tokio::test]
#[serial]
async fn login_menyimpan_hash_sesi_dan_logout_mencabutnya() {
    let pool = test_pool().await;
    reset_users(&pool).await;
    let user = seed_user(&pool, "budi@contoh.com", "rahasia123", true).await;

    let users = SqlxUserRepository::new(pool.clone());
    let sessions = SqlxSessionRepository::new(pool.clone());

    let hasil = LoginHandler::new(&users, &sessions)
        .handle(
            LoginCommand {
                email: "BUDI@contoh.com".into(),
                password: "rahasia123".into(),
            },
            SECRET,
            3600,
        )
        .await
        .expect("login harus sukses");

    assert_eq!(hasil.user.id, user.id);

    let sesi = sessions
        .find_by_token_hash(&hash_token(&hasil.token))
        .await
        .expect("select sesi sukses")
        .expect("sesi harus ada");
    assert_ne!(sesi.token_hash, hasil.token);
    assert!(sesi.revoked_at.is_none());

    LogoutHandler::new(&sessions)
        .handle(LogoutCommand {
            token: hasil.token.clone(),
        })
        .await
        .expect("logout harus sukses");

    let setelah = sessions
        .find_by_token_hash(&hash_token(&hasil.token))
        .await
        .expect("select sesi sukses")
        .expect("sesi harus tetap ada");
    assert!(setelah.revoked_at.is_some());
}

#[tokio::test]
#[serial]
async fn login_menolak_password_salah_dan_user_nonaktif() {
    let pool = test_pool().await;
    reset_users(&pool).await;
    seed_user(&pool, "budi@contoh.com", "rahasia123", true).await;
    seed_user(&pool, "nonaktif@contoh.com", "rahasia123", false).await;

    let users = SqlxUserRepository::new(pool.clone());
    let sessions = SqlxSessionRepository::new(pool.clone());
    let handler = LoginHandler::new(&users, &sessions);

    let salah = handler
        .handle(
            LoginCommand {
                email: "budi@contoh.com".into(),
                password: "password-salah".into(),
            },
            SECRET,
            3600,
        )
        .await
        .expect_err("password salah harus ditolak");
    assert!(matches!(salah, AppError::Unauthorized(_)));

    let nonaktif = handler
        .handle(
            LoginCommand {
                email: "nonaktif@contoh.com".into(),
                password: "rahasia123".into(),
            },
            SECRET,
            3600,
        )
        .await
        .expect_err("user nonaktif harus ditolak");
    assert!(matches!(nonaktif, AppError::Unauthorized(_)));

    assert_eq!(sessions_count(&pool).await, 0);
}

async fn buat_sesi(
    sessions: &SqlxSessionRepository,
    user_id: uuid::Uuid,
    token_hash: &str,
    expires_at: jiff::Timestamp,
    revoked: bool,
) {
    sessions
        .create(&identity::ports::session_repository::Session {
            id: uuid::Uuid::now_v7(),
            user_id,
            token_hash: token_hash.into(),
            expires_at,
            revoked_at: revoked.then(jiff::Timestamp::now),
            created_at: jiff::Timestamp::now(),
        })
        .await
        .expect("insert sesi sukses");
}

#[tokio::test]
#[serial]
async fn purge_menghapus_sesi_dicabut_dan_kedaluwarsa_saja() {
    let pool = test_pool().await;
    reset_users(&pool).await;
    let user = seed_user(&pool, "purge@contoh.com", "rahasia123", true).await;
    let sessions = SqlxSessionRepository::new(pool.clone());

    let nanti = jiff::Timestamp::from_second(jiff::Timestamp::now().as_second() + 3600)
        .expect("timestamp valid");
    let kemarin = jiff::Timestamp::from_second(jiff::Timestamp::now().as_second() - 3600)
        .expect("timestamp valid");

    buat_sesi(&sessions, user.id, "hash-aktif", nanti, false).await;
    buat_sesi(&sessions, user.id, "hash-kedaluwarsa", kemarin, false).await;
    buat_sesi(&sessions, user.id, "hash-dicabut", nanti, true).await;

    let dihapus = sessions.purge_inactive().await.expect("purge harus sukses");

    // Sesi test ini saja yang diperiksa agar baris test lain tidak ikut dinilai.
    assert!(dihapus >= 2, "purge harus menghapus sesi test ini");
    for hash in ["hash-kedaluwarsa", "hash-dicabut"] {
        assert!(
            sessions
                .find_by_token_hash(hash)
                .await
                .expect("select sukses")
                .is_none(),
            "sesi tidak aktif harus terhapus"
        );
    }
    assert!(
        sessions
            .find_by_token_hash("hash-aktif")
            .await
            .expect("select sukses")
            .is_some(),
        "sesi aktif tidak boleh ikut terhapus"
    );
    assert_eq!(sessions_count(&pool).await, 1);
}

async fn sessions_count(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar(
        "SELECT CAST(COUNT(*) AS SIGNED) FROM user_sessions WHERE user_id IN \
         (SELECT id FROM users WHERE email IN \
         ('budi@contoh.com', 'nonaktif@contoh.com', 'purge@contoh.com'))",
    )
    .fetch_one(pool)
    .await
    .expect("hitung sesi sukses")
}
