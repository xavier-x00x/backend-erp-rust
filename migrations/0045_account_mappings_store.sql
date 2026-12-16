-- Tambah store_id ke account_mappings (multi-cabang; NULL = global).
ALTER TABLE account_mappings
    ADD COLUMN store_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL
        AFTER description;

ALTER TABLE account_mappings
    ADD KEY idx_account_mappings_store (store_id);