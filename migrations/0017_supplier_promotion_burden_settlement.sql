-- Wiring beban promo supplier ke pembayaran pembelian.
ALTER TABLE sales_item_promotions
    ADD COLUMN settled_at TIMESTAMP NULL,
    ADD COLUMN settled_purchase_invoice_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    ADD KEY idx_sip_settled (settled_at),
    ADD CONSTRAINT fk_sip_settled_invoice
        FOREIGN KEY (settled_purchase_invoice_id) REFERENCES purchase_invoices (id);

CREATE INDEX idx_sip_promotion_settled
    ON sales_item_promotions (promotion_id, settled_at);