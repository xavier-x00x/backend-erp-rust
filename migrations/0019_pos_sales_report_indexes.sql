-- ============================================================
-- 0019_pos_sales_report_indexes.sql
-- Indeks tambahan untuk laporan POS dan sales (rentang tanggal,
-- sesi, dan retur per invoice) agar query tidak full scan.
-- File lama tidak diubah; perubahan skema memakai file baru.
-- ============================================================

SET NAMES utf8mb4;

-- pos_returns dibaca per rentang created_at pada laporan sales.
SET @ada := (
    SELECT COUNT(*)
    FROM information_schema.statistics
    WHERE table_schema = DATABASE()
      AND table_name = 'pos_returns'
      AND index_name = 'idx_pos_returns_created'
);
SET @sql := IF(
    @ada = 0,
    'CREATE INDEX idx_pos_returns_created ON pos_returns (created_at)',
    'DO 0'
);
PREPARE stmt FROM @sql;
EXECUTE stmt;
DEALLOCATE PREPARE stmt;

-- Z-report membaca invoice per sesi dengan urutan created_at.
SET @ada := (
    SELECT COUNT(*)
    FROM information_schema.statistics
    WHERE table_schema = DATABASE()
      AND table_name = 'pos_invoices'
      AND index_name = 'idx_pos_invoices_session_created'
);
SET @sql := IF(
    @ada = 0,
    'CREATE INDEX idx_pos_invoices_session_created ON pos_invoices (pos_session_id, created_at)',
    'DO 0'
);
PREPARE stmt FROM @sql;
EXECUTE stmt;
DEALLOCATE PREPARE stmt;

-- Z-report membaca retur per sesi dengan urutan created_at.
SET @ada := (
    SELECT COUNT(*)
    FROM information_schema.statistics
    WHERE table_schema = DATABASE()
      AND table_name = 'pos_returns'
      AND index_name = 'idx_pos_returns_session_created'
);
SET @sql := IF(
    @ada = 0,
    'CREATE INDEX idx_pos_returns_session_created ON pos_returns (pos_session_id, created_at)',
    'DO 0'
);
PREPARE stmt FROM @sql;
EXECUTE stmt;
DEALLOCATE PREPARE stmt;

-- Retur per invoice (halaman detail invoice) diurutkan created_at.
SET @ada := (
    SELECT COUNT(*)
    FROM information_schema.statistics
    WHERE table_schema = DATABASE()
      AND table_name = 'pos_returns'
      AND index_name = 'idx_pos_returns_invoice_created'
);
SET @sql := IF(
    @ada = 0,
    'CREATE INDEX idx_pos_returns_invoice_created ON pos_returns (pos_invoice_id, created_at)',
    'DO 0'
);
PREPARE stmt FROM @sql;
EXECUTE stmt;
DEALLOCATE PREPARE stmt;
