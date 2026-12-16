-- Tambah store_id ke tabel POS (multi-cabang; NULL = turunan dari warehouse).
ALTER TABLE pos_registers
    ADD COLUMN store_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL
        AFTER warehouse_id;
ALTER TABLE pos_sessions
    ADD COLUMN store_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL
        AFTER warehouse_id;
ALTER TABLE pos_invoices
    ADD COLUMN store_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL
        AFTER pos_session_id;
ALTER TABLE pos_returns
    ADD COLUMN store_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL
        AFTER pos_session_id;