-- ============================================================
-- 0005_add_product_prices.sql
-- Tabel harga produk per daftar harga dan satuan.
-- ============================================================

CREATE TABLE IF NOT EXISTS product_prices (
    id            CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    price_list_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    product_id    CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    uom_id        CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    markup_pct    DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    sell_price    DECIMAL(19,2) NOT NULL,
    created_at    DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at    DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                              ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    KEY idx_product_prices_price_list (price_list_id),
    KEY idx_product_prices_product (product_id),
    CONSTRAINT fk_product_prices_price_list FOREIGN KEY (price_list_id) REFERENCES price_lists (id)
        ON DELETE CASCADE,
    CONSTRAINT fk_product_prices_product FOREIGN KEY (product_id) REFERENCES products (id),
    CONSTRAINT fk_product_prices_uom FOREIGN KEY (uom_id) REFERENCES uoms (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
