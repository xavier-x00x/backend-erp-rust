-- ============================================================
-- 0003_add_unique_indexes.sql
-- Indeks unik yang dibutuhkan Fase 5.
--
-- 1. brands.name unik (nama brand duplikat harus 409, bukan 201).
-- 2. user_sessions.token_hash unik (satu hash = satu sesi, lookup logout).
--
-- MySQL tidak punya `CREATE INDEX IF NOT EXISTS`, jadi setiap indeks dibuat
-- lewat prepared statement yang dicek dari information_schema agar file ini
-- aman dijalankan ulang (rules.md 17.4).
-- ============================================================

SET NAMES utf8mb4;

-- Bila tabel sudah berisi nama brand duplikat, indeks gagal dibuat. Hapus atau
-- ganti nama duplikat lebih dulu; jangan menambahkan IGNORE karena akan
-- menyisakan data yang tidak konsisten.

SET @ada := (
    SELECT COUNT(*)
    FROM information_schema.statistics
    WHERE table_schema = DATABASE()
      AND table_name = 'brands'
      AND index_name = 'uq_brands_name'
);
SET @sql := IF(
    @ada = 0,
    'CREATE UNIQUE INDEX uq_brands_name ON brands (name)',
    'DO 0'
);
PREPARE stmt FROM @sql;
EXECUTE stmt;
DEALLOCATE PREPARE stmt;

SET @ada := (
    SELECT COUNT(*)
    FROM information_schema.statistics
    WHERE table_schema = DATABASE()
      AND table_name = 'user_sessions'
      AND index_name = 'uq_user_sessions_token_hash'
);
SET @sql := IF(
    @ada = 0,
    'CREATE UNIQUE INDEX uq_user_sessions_token_hash ON user_sessions (token_hash)',
    'DO 0'
);
PREPARE stmt FROM @sql;
EXECUTE stmt;
DEALLOCATE PREPARE stmt;
