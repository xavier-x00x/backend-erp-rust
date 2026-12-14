-- Tambah warehouse_id pada purchase_returns agar retur pembelian mengurangi
-- stok inventory_stocks (gudang sumber), bukan kolom agregat products.stock_quantity.
ALTER TABLE purchase_returns
    ADD COLUMN warehouse_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    ADD CONSTRAINT fk_purchase_returns_warehouse
        FOREIGN KEY (warehouse_id) REFERENCES warehouses(id);

CREATE INDEX idx_purchase_returns_warehouse ON purchase_returns(warehouse_id);