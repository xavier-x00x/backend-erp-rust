//! Test integrasi batas percobaan PIN terhadap MySQL lokal `noto_test`.
//!
//! Alur: PIN salah sampai terkunci → kolom hitungan dan kunci terisi → admin
//! menyetel PIN baru → kedua kolom itu kembali kosong dan PIN baru langsung
//! berlaku.

use identity::{
    cqrs::commands::{
        set_pin::{SetPinCommand, SetPinHandler},
        verify_pin::{VerifyPinCommand, VerifyPinHandler},
    },
    domain::pin::PIN_MAX_ATTEMPTS,
    infrastructure::repositories::pin_repository::SqlxPinRepository,
};
use serial_test::serial;
use shared::{error::AppError, password::hash_password};
use sqlx::MySqlPool;
use uuid::Uuid;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";
const PIN_LAMA: &str = "123456";
const PIN_BARU: &str = "654321";
const PREFIX_EMAIL: &str = "pin-lock-";

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL)
        .await
        .expect("database noto_test harus bisa diakses")
}

async fn reset_users(pool: &MySqlPool) {
    sqlx::query(
        "DELETE FROM user_sessions WHERE user_id IN (SELECT id FROM users WHERE email LIKE ?)",
    )
    .bind(format!("{PREFIX_EMAIL}%"))
    .execute(pool)
    .await
    .expect("reset sesi uji sukses");
    sqlx::query("DELETE FROM users WHERE email LIKE ?")
        .bind(format!("{PREFIX_EMAIL}%"))
        .execute(pool)
        .await
        .expect("reset user uji sukses");
}

/// Menyimpan satu user aktif beserta hash PIN lama.
async fn seed_user(pool: &MySqlPool, email: &str) -> Uuid {
    let id = Uuid::now_v7();
    let password_hash = hash_password("rahasia123").expect("hash password sukses");
    let pin_hash = hash_password(PIN_LAMA).expect("hash PIN sukses");

    sqlx::query(
        "INSERT INTO users (id, email, password_hash, pin_hash, full_name, is_active, role) \
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id.to_string())
    .bind(email)
    .bind(password_hash)
    .bind(pin_hash)
    .bind("Approver Uji")
    .bind(true)
    .bind("admin")
    .execute(pool)
    .await
    .expect("insert user uji sukses");

    id
}

/// Nilai kolom batas PIN langsung dari baris `users`.
async fn kolom_batas_pin(pool: &MySqlPool, user_id: Uuid) -> (i32, Option<String>) {
    sqlx::query_as(
        "SELECT pin_failed_attempts, DATE_FORMAT(pin_locked_until, '%Y-%m-%d %H:%i:%s') \
         FROM users WHERE id = ?",
    )
    .bind(user_id.to_string())
    .fetch_one(pool)
    .await
    .expect("keadaan PIN terbaca")
}

async fn coba_pin(pins: &SqlxPinRepository, user_id: Uuid, pin: &str) -> Result<Uuid, AppError> {
    VerifyPinHandler::new(pins)
        .handle(VerifyPinCommand {
            user_id,
            pin: pin.into(),
        })
        .await
}

#[tokio::test]
#[serial]
async fn pin_baru_setelah_terkunci_mengosongkan_kolom_batas_pin() {
    let pool = test_pool().await;
    reset_users(&pool).await;

    let user_id = seed_user(&pool, "pin-lock-approver@contoh.com").await;
    let pins = SqlxPinRepository::new(pool.clone());

    for _ in 0..PIN_MAX_ATTEMPTS {
        let err = coba_pin(&pins, user_id, "000000")
            .await
            .expect_err("PIN salah harus ditolak");
        assert!(matches!(err, AppError::Unauthorized(_)));
    }

    // PIN terkunci di database: hitungan penuh dan waktu kunci terisi.
    let (percobaan, locked_until) = kolom_batas_pin(&pool, user_id).await;
    assert_eq!(percobaan, PIN_MAX_ATTEMPTS as i32);
    assert!(
        locked_until.is_some(),
        "pin_locked_until harus terisi setelah batas tercapai"
    );

    let err = coba_pin(&pins, user_id, PIN_LAMA)
        .await
        .expect_err("PIN benar pun ditolak selama kunci berjalan");
    assert!(matches!(err, AppError::RateLimited(_)));

    SetPinHandler::new(&pins)
        .handle(SetPinCommand {
            user_id,
            pin: PIN_BARU.into(),
        })
        .await
        .expect("penetapan PIN baru harus sukses");

    // Menyetel PIN baru mengosongkan hitungan salah dan waktu kunci.
    let (percobaan, locked_until) = kolom_batas_pin(&pool, user_id).await;
    assert_eq!(percobaan, 0);
    assert!(
        locked_until.is_none(),
        "pin_locked_until harus kosong setelah PIN baru disetel"
    );

    // PIN baru langsung berlaku, PIN lama tidak.
    assert_eq!(
        coba_pin(&pins, user_id, PIN_BARU)
            .await
            .expect("PIN baru harus lolos"),
        user_id
    );

    let err = coba_pin(&pins, user_id, PIN_LAMA)
        .await
        .expect_err("PIN lama harus ditolak");
    assert!(matches!(err, AppError::Unauthorized(_)));

    reset_users(&pool).await;
}
