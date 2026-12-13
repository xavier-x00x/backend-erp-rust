-- Skala kuantitas adjustment/disposal mengikuti Go: DECIMAL(15,4).
ALTER TABLE stock_adjustments
    MODIFY COLUMN quantity DECIMAL(15,4) NOT NULL;

ALTER TABLE stock_disposals
    MODIFY COLUMN quantity DECIMAL(15,4) NOT NULL;