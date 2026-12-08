-- ============================================================
-- 0006_add_product_uom_conversions.sql
-- Tabel konversi satuan produk.
-- ============================================================

CREATE TABLE IF NOT EXISTS product_uom_conversions (
    id              CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    product_id      CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    uom_id          CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    conversion_rate DECIMAL(19,4) NOT NULL DEFAULT 1.0000,
    barcode         VARCHAR(255) NULL,
    length          DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    width           DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    height          DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    weight          DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    is_stackable    BOOLEAN NOT NULL DEFAULT FALSE,
    max_stack_layer INT NOT NULL DEFAULT 0,
    created_at      DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at      DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                                ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    KEY idx_product_uom_conversions_product (product_id),
    KEY idx_product_uom_conversions_uom (uom_id),
    CONSTRAINT fk_puc_product FOREIGN KEY (product_id) REFERENCES products (id),
    CONSTRAINT fk_puc_uom FOREIGN KEY (uom_id) REFERENCES uoms (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
