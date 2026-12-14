-- Pastikan ada gudang default untuk backfill (bila belum ada).
INSERT INTO warehouses (id, name, code)
SELECT UUID(), 'Gudang Default', 'WH-DEFAULT'
WHERE NOT EXISTS (SELECT 1 FROM warehouses);

-- Tambah warehouse_id pada pos_registers dan pos_sessions agar penjualan POS
-- mengurangi/menambah stok inventory_stocks per gudang, bukan kolom agregat
-- products.stock_quantity.
ALTER TABLE pos_registers
    ADD COLUMN warehouse_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL;

UPDATE pos_registers SET warehouse_id = (SELECT id FROM warehouses ORDER BY created_at LIMIT 1);

ALTER TABLE pos_registers
    MODIFY COLUMN warehouse_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    ADD CONSTRAINT fk_pos_registers_warehouse
        FOREIGN KEY (warehouse_id) REFERENCES warehouses(id);

ALTER TABLE pos_sessions
    ADD COLUMN warehouse_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL;

UPDATE pos_sessions SET warehouse_id = (SELECT warehouse_id FROM pos_registers WHERE pos_registers.id = pos_sessions.pos_register_id);

ALTER TABLE pos_sessions
    MODIFY COLUMN warehouse_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    ADD CONSTRAINT fk_pos_sessions_warehouse
        FOREIGN KEY (warehouse_id) REFERENCES warehouses(id);

CREATE INDEX idx_pos_registers_warehouse ON pos_registers(warehouse_id);
CREATE INDEX idx_pos_sessions_warehouse ON pos_sessions(warehouse_id);