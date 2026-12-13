-- Skala mengikuti Go: kuantitas batch produksi dan item surat jalan DECIMAL(10,2).
ALTER TABLE production_batches
    MODIFY COLUMN quantity_planned DECIMAL(10,2) NOT NULL,
    MODIFY COLUMN quantity_produced DECIMAL(10,2) NOT NULL DEFAULT 0;

ALTER TABLE stock_transfer_items
    MODIFY COLUMN qty_requested DECIMAL(10,2) NOT NULL,
    MODIFY COLUMN qty_sent DECIMAL(10,2) NOT NULL,
    MODIFY COLUMN qty_received DECIMAL(10,2) NOT NULL DEFAULT 0,
    MODIFY COLUMN qty_damaged DECIMAL(10,2) NOT NULL DEFAULT 0,
    MODIFY COLUMN qty_lost DECIMAL(10,2) NOT NULL DEFAULT 0,
    MODIFY COLUMN qty_over DECIMAL(10,2) NOT NULL DEFAULT 0;
