-- Batch produksi Go berisi banyak output dan terikat ke gudang.
ALTER TABLE production_batches
    ADD COLUMN warehouse_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL AFTER batch_number,
    ADD COLUMN notes TEXT NULL AFTER work_center_id,
    ADD CONSTRAINT fk_production_batches_wh FOREIGN KEY (warehouse_id) REFERENCES warehouses (id);

CREATE TABLE IF NOT EXISTS production_batch_outputs (
    id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL PRIMARY KEY,
    batch_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    product_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    product_name VARCHAR(255) NOT NULL,
    planned_qty DECIMAL(10,2) NOT NULL DEFAULT 0.00,
    actual_qty DECIMAL(10,2) NOT NULL DEFAULT 0.00,
    uom_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    uom_code VARCHAR(50) NOT NULL,
    created_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6) ON UPDATE CURRENT_TIMESTAMP(6),
    KEY idx_pbo_batch (batch_id),
    CONSTRAINT fk_pbo_batch FOREIGN KEY (batch_id) REFERENCES production_batches (id) ON DELETE CASCADE,
    CONSTRAINT fk_pbo_product FOREIGN KEY (product_id) REFERENCES products (id),
    CONSTRAINT fk_pbo_uom FOREIGN KEY (uom_id) REFERENCES uoms (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
