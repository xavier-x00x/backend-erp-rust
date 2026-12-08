-- ============================================================
-- 0004_seed_core.sql
-- Data awal minimal agar aplikasi bisa dipakai (schema.md bagian 6).
--
-- Jalankan SETELAH 0001, 0002, dan 0003:
--   mysql -h 127.0.0.1 -P 3306 -u root --skip-password noto \
--     < migrations/0004_seed_core.sql
--
-- Sifat file ini:
--   1. Idempoten: memakai INSERT IGNORE, jadi aman dijalankan ulang.
--   2. Tidak menimpa data yang sudah ada. Bila ingin mengembalikan isi seed ke
--      kondisi awal, hapus barisnya dulu (atau pakai UUID tetap di bawah).
--   3. Semua ID sengaja tetap (bukan UUID acak) supaya mudah dirujuk di
--      dokumentasi dan test. ID seed selalu berakhiran 0000-0000000000XX.
--
-- Akun admin bawaan:
--   email    : admin@noto.local
--   password : Admin#12345
--   role     : admin (selalu lolos cek permission, lihat PermissionChecker)
--
-- GANTI PASSWORD AKUN INI sebelum dipakai di server sungguhan:
--   PUT /api/v1/identity/me/password  (wajib password lama), atau
--   PUT /api/v1/identity/users/{id}/password (admin lain).
--
-- Hash bcrypt di bawah dibuat dengan perintah berikut (cost default 12):
--   cargo run -q -p shared --example hash_password -- 'Admin#12345'
-- ============================================================

SET NAMES utf8mb4;

-- ------------------------------------------------------------
-- Role
-- ------------------------------------------------------------
INSERT IGNORE INTO roles (id, name, description) VALUES
    ('00000000-0000-4000-8000-000000000001', 'admin',   'Akses penuh ke semua modul'),
    ('00000000-0000-4000-8000-000000000002', 'manager', 'Mengelola operasional harian'),
    ('00000000-0000-4000-8000-000000000003', 'cashier', 'Operator kasir / POS');

-- ------------------------------------------------------------
-- Permission untuk endpoint yang sudah dilindungi middleware.
-- Format kode: modul.aksi (huruf kecil). Tambah baris baru di sini setiap
-- kali ada endpoint baru yang memakai PermissionGuard.
-- ------------------------------------------------------------
INSERT IGNORE INTO permissions (id, name, code, description) VALUES
    ('00000000-0000-4000-8000-000000000101', 'Baca user',
     'identity.user.read',   'Melihat daftar dan detail user'),
    ('00000000-0000-4000-8000-000000000102', 'Kelola user',
     'identity.user.manage', 'Membuat, mengubah, dan menonaktifkan user'),
    ('00000000-0000-4000-8000-000000000103', 'Kelola role',
     'identity.role.manage', 'Mengelola role, permission, dan pemetaannya');

-- Role admin mendapat semua permission yang ada.
INSERT IGNORE INTO role_permissions (role_id, permission_id)
SELECT '00000000-0000-4000-8000-000000000001', p.id FROM permissions p;

-- ------------------------------------------------------------
-- Akun admin
-- ------------------------------------------------------------
INSERT IGNORE INTO users (id, email, password_hash, full_name, is_active, role) VALUES
    ('00000000-0000-4000-8000-000000000201',
     'admin@noto.local',
     '$2b$12$LASQFxitqTJt0K/ZX.JktunAVfJE5VayXNecp/vRYBRL1ynT6IkRW',
     'Administrator',
     TRUE,
     'admin');

-- ------------------------------------------------------------
-- Satuan (uoms)
-- ------------------------------------------------------------
INSERT IGNORE INTO uoms (id, code, name, abbreviation) VALUES
    ('00000000-0000-4000-8000-000000000301', 'PCS', 'Piece',    'pcs'),
    ('00000000-0000-4000-8000-000000000302', 'BOX', 'Box',      'box'),
    ('00000000-0000-4000-8000-000000000303', 'KG',  'Kilogram', 'kg'),
    ('00000000-0000-4000-8000-000000000304', 'LTR', 'Liter',    'ltr');

-- ------------------------------------------------------------
-- Pajak (taxes)
-- ------------------------------------------------------------
INSERT IGNORE INTO taxes (id, code, name, rate) VALUES
    ('00000000-0000-4000-8000-000000000401', 'PPN11', 'PPN 11%', 11.00);

-- ------------------------------------------------------------
-- Metode pembayaran (payment_methods)
-- ------------------------------------------------------------
INSERT IGNORE INTO payment_methods (id, code, name) VALUES
    ('00000000-0000-4000-8000-000000000501', 'CASH',     'Tunai'),
    ('00000000-0000-4000-8000-000000000502', 'TRANSFER', 'Transfer Bank'),
    ('00000000-0000-4000-8000-000000000503', 'QRIS',     'QRIS');

-- ------------------------------------------------------------
-- Register POS default
-- ------------------------------------------------------------
INSERT IGNORE INTO pos_registers (id, name, code, status, starting_cash) VALUES
    ('00000000-0000-4000-8000-000000000601', 'Kasir Utama', 'POS-01', 'active', 0.00);

-- ------------------------------------------------------------
-- Chart of accounts dasar
-- parent_id dibiarkan NULL: akun seed ini berdiri sendiri, bukan turunan.
-- ------------------------------------------------------------
INSERT IGNORE INTO chart_of_accounts (id, code, name, type) VALUES
    ('00000000-0000-4000-8000-000000000701', '1-1000', 'Kas',                 'Asset'),
    ('00000000-0000-4000-8000-000000000702', '1-1100', 'Bank',                'Asset'),
    ('00000000-0000-4000-8000-000000000703', '1-1200', 'Piutang Usaha',       'Asset'),
    ('00000000-0000-4000-8000-000000000704', '1-1300', 'Persediaan',          'Asset'),
    ('00000000-0000-4000-8000-000000000705', '2-1000', 'Utang Usaha',         'Liability'),
    ('00000000-0000-4000-8000-000000000706', '3-1000', 'Modal',               'Equity'),
    ('00000000-0000-4000-8000-000000000707', '4-1000', 'Pendapatan Penjualan', 'Revenue'),
    ('00000000-0000-4000-8000-000000000708', '5-1000', 'Harga Pokok Penjualan', 'Expense'),
    ('00000000-0000-4000-8000-000000000709', '6-1000', 'Beban Operasional',   'Expense');
