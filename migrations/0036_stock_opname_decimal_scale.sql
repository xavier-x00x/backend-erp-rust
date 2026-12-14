-- Migrasi kuantitas stok opname ke DECIMAL(15,3) sesuai aturan keras.
-- Kolom physical_count, system_count, dan variance (generated) sebelumnya INT.

ALTER TABLE stock_opnames
    MODIFY COLUMN physical_count DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN system_count DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN variance DECIMAL(15,3) GENERATED ALWAYS AS ((physical_count - system_count)) STORED;
