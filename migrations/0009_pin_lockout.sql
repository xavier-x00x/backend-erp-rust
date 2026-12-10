-- 0009: batas percobaan PIN salah.
--
-- PIN hanya 6 angka, jadi tanpa batas percobaan PIN bisa ditebak sampai habis.
-- Setelah `pin_failed_attempts` mencapai batas (5), `pin_locked_until` diisi
-- dan verifikasi PIN untuk user itu ditolak sementara (15 menit).
--
-- Idempotent: aman dijalankan ulang.

SET @column_exists := (
    SELECT COUNT(*)
    FROM information_schema.COLUMNS
    WHERE TABLE_SCHEMA = DATABASE()
      AND TABLE_NAME = 'users'
      AND COLUMN_NAME = 'pin_failed_attempts'
);

SET @statement := IF(
    @column_exists = 0,
    'ALTER TABLE users ADD COLUMN pin_failed_attempts INT NOT NULL DEFAULT 0 AFTER pin_hash',
    'SELECT 1'
);

PREPARE add_pin_attempts FROM @statement;
EXECUTE add_pin_attempts;
DEALLOCATE PREPARE add_pin_attempts;

SET @column_exists := (
    SELECT COUNT(*)
    FROM information_schema.COLUMNS
    WHERE TABLE_SCHEMA = DATABASE()
      AND TABLE_NAME = 'users'
      AND COLUMN_NAME = 'pin_locked_until'
);

SET @statement := IF(
    @column_exists = 0,
    'ALTER TABLE users ADD COLUMN pin_locked_until DATETIME(6) NULL AFTER pin_failed_attempts',
    'SELECT 1'
);

PREPARE add_pin_locked FROM @statement;
EXECUTE add_pin_locked;
DEALLOCATE PREPARE add_pin_locked;
