-- Skala stok mengikuti Go: DECIMAL(15,3) untuk quantity dan reserved_qty.
ALTER TABLE inventory_stocks
    MODIFY COLUMN quantity DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN reserved_qty DECIMAL(15,3) NOT NULL DEFAULT 0;
