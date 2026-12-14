-- Aturan keras angka untuk modul penjualan dan catalog: kuantitas DECIMAL(15,3).
SET FOREIGN_KEY_CHECKS = 0;

ALTER TABLE pos_invoice_items
    MODIFY COLUMN quantity DECIMAL(15,3) NOT NULL;

ALTER TABLE pos_return_items
    MODIFY COLUMN quantity DECIMAL(15,3) NOT NULL;

ALTER TABLE store_product_assortments
    MODIFY COLUMN display_facing_qty DECIMAL(15,3) NOT NULL DEFAULT 1;

SET FOREIGN_KEY_CHECKS = 1;
