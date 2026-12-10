-- ============================================================
-- 0015_pos_session_cash.sql
-- Kolom kas aktual dan selisih saat sesi POS ditutup.
-- File lama tidak diubah; perubahan skema memakai file baru.
-- ============================================================

ALTER TABLE pos_sessions
    ADD COLUMN end_cash DECIMAL(19,2) NULL AFTER expected_cash,
    ADD COLUMN cash_difference DECIMAL(19,2) NULL AFTER end_cash;
