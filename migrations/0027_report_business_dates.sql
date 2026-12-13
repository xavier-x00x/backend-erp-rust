-- Laporan memakai tanggal bisnis dan status dokumen seperti Go.
ALTER TABLE stock_disposals
    ADD COLUMN disposal_date DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6) AFTER reference_number,
    ADD COLUMN status VARCHAR(20) NOT NULL DEFAULT 'POSTED' AFTER notes;
UPDATE stock_disposals SET disposal_date = created_at;
CREATE INDEX idx_stock_disposals_date ON stock_disposals (warehouse_id, product_id, disposal_date);

ALTER TABLE stock_adjustments
    ADD COLUMN adjustment_date DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6) AFTER reference_number,
    ADD COLUMN status VARCHAR(20) NOT NULL DEFAULT 'POSTED' AFTER notes;
UPDATE stock_adjustments SET adjustment_date = created_at;
CREATE INDEX idx_stock_adjustments_date ON stock_adjustments (warehouse_id, product_id, adjustment_date);

ALTER TABLE stock_opnames
    ADD COLUMN opname_date DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6) AFTER checked_by;
UPDATE stock_opnames SET opname_date = created_at;
CREATE INDEX idx_stock_opnames_date ON stock_opnames (warehouse_id, product_id, opname_date);

ALTER TABLE pos_invoices
    ADD COLUMN invoice_date DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6) AFTER total_amount;
UPDATE pos_invoices SET invoice_date = created_at;
CREATE INDEX idx_pos_invoices_date_status ON pos_invoices (invoice_date, status);
