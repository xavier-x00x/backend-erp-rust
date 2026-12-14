-- Aturan keras angka untuk modul pembelian: kuantitas DECIMAL(15,3).
SET FOREIGN_KEY_CHECKS = 0;

ALTER TABLE goods_receipt_items
    MODIFY COLUMN quantity DECIMAL(15,3) NOT NULL,
    MODIFY COLUMN rejected_quantity DECIMAL(15,3) NOT NULL DEFAULT 0;

ALTER TABLE purchase_order_items
    MODIFY COLUMN quantity DECIMAL(15,3) NOT NULL;

ALTER TABLE purchase_invoice_items
    MODIFY COLUMN quantity DECIMAL(15,3) NOT NULL;

ALTER TABLE purchase_return_items
    MODIFY COLUMN quantity DECIMAL(15,3) NOT NULL;

ALTER TABLE product_suppliers
    MODIFY COLUMN min_order_quantity DECIMAL(15,3) NOT NULL DEFAULT 1,
    MODIFY COLUMN safety_stock_quantity DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN max_stock_quantity DECIMAL(15,3) NOT NULL DEFAULT 0;

ALTER TABLE purchase_order_plannings
    MODIFY COLUMN current_stock DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN safety_stock DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN reorder_point DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN recommended_order_qty DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN order_qty DECIMAL(15,3) NOT NULL DEFAULT 0;

SET FOREIGN_KEY_CHECKS = 1;
