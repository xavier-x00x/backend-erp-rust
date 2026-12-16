-- Aturan keras angka: kuantitas memakai DECIMAL(15,3).
-- promotion_usage_logs.qty_used adalah kolom INT terakhir yang menyimpan kuantitas.
ALTER TABLE promotion_usage_logs
    MODIFY COLUMN qty_used DECIMAL(15,3) NOT NULL DEFAULT 0.000;
