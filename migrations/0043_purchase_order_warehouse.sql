-- Tambah warehouse_id ke purchase_orders (multi-gudang).
ALTER TABLE purchase_orders
    ADD COLUMN warehouse_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL
        AFTER expected_delivery;

ALTER TABLE purchase_orders
    ADD CONSTRAINT fk_purchase_orders_warehouse
        FOREIGN KEY (warehouse_id) REFERENCES warehouses(id)
        ON DELETE SET NULL;