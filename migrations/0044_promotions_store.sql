-- Tambah store_id ke promotions (multi-cabang; NULL = global).
ALTER TABLE promotions
    ADD COLUMN store_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL
        AFTER description;

ALTER TABLE promotions
    ADD KEY idx_promotions_store (store_id);