-- ============================================================
-- 0002_add_indexes.sql
-- Indeks tambahan untuk query yang sering dipakai.
-- Indeks FK dan UNIQUE sudah dibuat otomatis oleh InnoDB.
-- ============================================================

-- Pencarian produk berdasarkan nama (prefix search)
CREATE INDEX idx_products_name ON products (name);

-- Daftar produk aktif per brand
CREATE INDEX idx_products_brand_active ON products (brand_id, is_active);

-- Riwayat stok per gudang dalam rentang tanggal
CREATE INDEX idx_stock_opnames_created ON stock_opnames (created_at);
CREATE INDEX idx_stock_adjustments_created ON stock_adjustments (created_at);
CREATE INDEX idx_stock_disposals_created ON stock_disposals (created_at);

-- Daftar invoice yang belum lunas (aging AP)
CREATE INDEX idx_purchase_invoices_unpaid ON purchase_invoices (status, paid_amount, due_date);

-- Jurnal yang belum diposting
CREATE INDEX idx_journal_entries_unposted ON journal_entries (posted, entry_date);

-- Penjualan per sesi POS untuk laporan Z
CREATE INDEX idx_pos_invoices_session_status ON pos_invoices (pos_session_id, status);

-- Retur per invoice asal
CREATE INDEX idx_pos_returns_status ON pos_returns (status, created_at);

-- Sesi POS yang masih terbuka
CREATE INDEX idx_pos_sessions_open ON pos_sessions (status, start_time);
