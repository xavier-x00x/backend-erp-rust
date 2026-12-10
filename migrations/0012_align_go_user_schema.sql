-- Samakan skema `users` dengan model Go agar Go bisa login pada database yang
-- sama dengan Rust. Kolom baru dibuat nullable/bernilai default agar baris lama
-- tetap valid; data disalin dari kolom Rust yang sudah ada.
ALTER TABLE users
    ADD COLUMN name VARCHAR(100) NULL AFTER full_name,
    ADD COLUMN username VARCHAR(50) NULL AFTER name,
    ADD COLUMN phone VARCHAR(20) NULL AFTER username,
    ADD COLUMN store_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL AFTER phone,
    ADD COLUMN password VARCHAR(255) NULL AFTER password_hash,
    ADD COLUMN auth_provider VARCHAR(20) NOT NULL DEFAULT 'local' AFTER password,
    ADD COLUMN google_id VARCHAR(100) NULL AFTER auth_provider,
    ADD COLUMN pin VARCHAR(100) NULL AFTER google_id,
    ADD COLUMN avatar_url VARCHAR(255) NULL AFTER pin,
    ADD COLUMN last_login_at DATETIME(6) NULL AFTER avatar_url,
    ADD COLUMN deleted_at DATETIME(6) NULL AFTER updated_at;

UPDATE users
SET name = COALESCE(NULLIF(full_name, ''), email),
    username = id,
    password = password_hash,
    auth_provider = COALESCE(NULLIF(auth_provider, ''), 'local');

ALTER TABLE users
    ADD UNIQUE KEY uq_users_username (username),
    ADD UNIQUE KEY uq_users_phone (phone),
    ADD UNIQUE KEY uq_users_google_id (google_id);
