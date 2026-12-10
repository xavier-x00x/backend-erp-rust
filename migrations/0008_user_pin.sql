-- 0008: PIN persetujuan untuk tindakan istimewa (misalnya penerimaan
-- melebihi pesanan di modul purchasing).
--
-- PIN disimpan sebagai hash bcrypt, sama seperti password. Kolom NULL berarti
-- user belum punya PIN, sehingga persetujuan lewat PIN selalu ditolak.
--
-- Idempotent: aman dijalankan ulang.

SET @column_exists := (
    SELECT COUNT(*)
    FROM information_schema.COLUMNS
    WHERE TABLE_SCHEMA = DATABASE()
      AND TABLE_NAME = 'users'
      AND COLUMN_NAME = 'pin_hash'
);

SET @statement := IF(
    @column_exists = 0,
    'ALTER TABLE users ADD COLUMN pin_hash VARCHAR(255) NULL AFTER password_hash',
    'SELECT 1'
);

PREPARE add_pin FROM @statement;
EXECUTE add_pin;
DEALLOCATE PREPARE add_pin;
