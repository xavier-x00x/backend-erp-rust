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

async fn reset_users(pool: &MySqlPool) {
    // Sesi lebih dulu karena foreign key ke users.
    sqlx::query("DELETE FROM user_sessions")
        .execute(pool)
        .await
        .expect("reset user_sessions sukses");
    sqlx::query("DELETE FROM users")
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

    assert_eq!(sessions_revoked_count(&pool).await, 0);
}

async fn sessions_revoked_count(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT CAST(COUNT(*) AS SIGNED) FROM user_sessions")
        .fetch_one(pool)
        .await
        .expect("hitung sesi sukses")
}
