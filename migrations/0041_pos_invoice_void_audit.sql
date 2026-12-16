-- Jejak audit pembatalan (void) invoice POS.
ALTER TABLE pos_invoices
    ADD COLUMN voided_by_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    ADD COLUMN void_reason  VARCHAR(255) NULL,
    ADD COLUMN voided_at    DATETIME(6) NULL,
    ADD CONSTRAINT fk_pos_invoices_voided_by
        FOREIGN KEY (voided_by_id) REFERENCES users (id);
