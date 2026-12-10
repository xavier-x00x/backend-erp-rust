-- Go memakai soft delete (`deleted_at`) pada banyak tabel. Tambahkan kolom ini
-- agar Go bisa berjalan pada database yang sama dengan Rust.
ALTER TABLE roles ADD COLUMN deleted_at DATETIME(6) NULL;
ALTER TABLE permissions ADD COLUMN deleted_at DATETIME(6) NULL;
