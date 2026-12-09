-- ============================================================
-- 0007_partial_receiving_parity.sql
-- Kolom tambahan untuk parity penerimaan parsial dengan Go:
--   - goods_receipt_items.purchase_order_item_id (rujukan ke baris PO)
--   - goods_receipt_items.rejected_quantity + reject_reason
--   - goods_receipts.is_over_received_override + override_approved_by_id
-- Jalankan SETELAH 0001..0006.
-- ============================================================

SET NAMES utf8mb4;

ALTER TABLE goods_receipt_items
    ADD COLUMN purchase_order_item_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL AFTER goods_receipt_id,
    ADD COLUMN rejected_quantity INT NOT NULL DEFAULT 0 AFTER quantity,
    ADD COLUMN reject_reason TEXT NULL AFTER total_price,
    ADD KEY idx_gri_po_item (purchase_order_item_id),
    ADD CONSTRAINT fk_gri_po_item FOREIGN KEY (purchase_order_item_id)
        REFERENCES purchase_order_items (id);

ALTER TABLE goods_receipts
    ADD COLUMN is_over_received_override BOOLEAN NOT NULL DEFAULT FALSE AFTER status,
    ADD COLUMN override_approved_by_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL AFTER is_over_received_override,
    ADD KEY idx_gr_override (override_approved_by_id),
    ADD CONSTRAINT fk_gr_override_user FOREIGN KEY (override_approved_by_id) REFERENCES users (id);
