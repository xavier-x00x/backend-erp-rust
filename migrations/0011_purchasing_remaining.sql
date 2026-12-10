-- ============================================================
-- 0011_purchasing_remaining.sql
-- Sisa modul purchasing:
--   - direct goods receipt: goods_receipts tanpa PO + supplier
--   - purchase return: purchase_returns + purchase_return_items
--   - PO planning: purchase_order_plannings + kolom parameter di
--     product_suppliers
-- Jalankan SETELAH 0001..0010.
-- ============================================================

SET NAMES utf8mb4;

-- ------------------------------------------------------------
-- Direct goods receipt: penerimaan tanpa purchase order
-- ------------------------------------------------------------
ALTER TABLE goods_receipts
    MODIFY COLUMN purchase_order_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    ADD COLUMN supplier_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL AFTER purchase_order_id,
    ADD KEY idx_goods_receipts_supplier (supplier_id),
    ADD CONSTRAINT fk_purch_gr_supplier FOREIGN KEY (supplier_id) REFERENCES suppliers (id);

-- ------------------------------------------------------------
-- Purchase return: retur pembelian ke supplier
-- ------------------------------------------------------------
CREATE TABLE IF NOT EXISTS purchase_returns (
    id                  CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    return_number       VARCHAR(100) NOT NULL,
    return_date         DATE NOT NULL,
    purchase_invoice_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    supplier_id         CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    status              VARCHAR(50) NOT NULL DEFAULT 'draft',
    subtotal            DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    tax_amount          DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    total_amount        DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    notes               TEXT NULL,
    created_by          CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    posted_by           CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    posted_at           DATETIME(6) NULL,
    created_at          DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at          DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                                 ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_purchase_returns_number (return_number),
    KEY idx_purchase_returns_invoice (purchase_invoice_id),
    KEY idx_purchase_returns_supplier (supplier_id, status),
    CONSTRAINT fk_purch_pr_invoice FOREIGN KEY (purchase_invoice_id) REFERENCES purchase_invoices (id),
    CONSTRAINT fk_purch_pr_supplier FOREIGN KEY (supplier_id) REFERENCES suppliers (id),
    CONSTRAINT fk_purch_pr_created_by FOREIGN KEY (created_by) REFERENCES users (id),
    CONSTRAINT fk_purch_pr_posted_by FOREIGN KEY (posted_by) REFERENCES users (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS purchase_return_items (
    id                 CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    purchase_return_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    product_id         CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    quantity           INT NOT NULL,
    unit_price         DECIMAL(19,2) NOT NULL,
    total_price        DECIMAL(19,2) NOT NULL,
    PRIMARY KEY (id),
    KEY idx_purchase_return_items_return (purchase_return_id),
    KEY idx_purchase_return_items_product (product_id),
    CONSTRAINT fk_purch_pri_return FOREIGN KEY (purchase_return_id) REFERENCES purchase_returns (id)
        ON DELETE CASCADE,
    CONSTRAINT fk_purch_pri_product FOREIGN KEY (product_id) REFERENCES products (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- ------------------------------------------------------------
-- PO planning: parameter perhitungan per hubungan produk-supplier
-- ------------------------------------------------------------
ALTER TABLE product_suppliers
    ADD COLUMN average_daily_sales DECIMAL(19,2) NOT NULL DEFAULT 0.00 AFTER min_order_quantity,
    ADD COLUMN safety_stock_quantity INT NOT NULL DEFAULT 0 AFTER average_daily_sales,
    ADD COLUMN max_stock_quantity INT NOT NULL DEFAULT 0 AFTER safety_stock_quantity;

CREATE TABLE IF NOT EXISTS purchase_order_plannings (
    id                    CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    store_id              CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    product_id            CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    product_supplier_id   CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    supplier_id           CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    current_stock         INT NOT NULL DEFAULT 0,
    safety_stock          INT NOT NULL DEFAULT 0,
    reorder_point         INT NOT NULL DEFAULT 0,
    average_daily_sales   DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    lead_time_days        INT NOT NULL,
    recommended_order_qty INT NOT NULL DEFAULT 0,
    order_qty             INT NOT NULL DEFAULT 0,
    status                VARCHAR(20) NOT NULL DEFAULT 'PENDING',
    processed_by          CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    processed_at          DATETIME(6) NULL,
    purchase_order_id     CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    calculated_date       DATETIME(6) NOT NULL,
    created_at            DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at            DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                                   ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    KEY idx_planning_store_status (store_id, status),
    KEY idx_planning_product (product_id),
    CONSTRAINT fk_purch_planning_store FOREIGN KEY (store_id) REFERENCES stores (id),
    CONSTRAINT fk_purch_planning_product FOREIGN KEY (product_id) REFERENCES products (id),
    CONSTRAINT fk_purch_planning_ps FOREIGN KEY (product_supplier_id)
        REFERENCES product_suppliers (id),
    CONSTRAINT fk_purch_planning_supplier FOREIGN KEY (supplier_id) REFERENCES suppliers (id),
    CONSTRAINT fk_purch_planning_po FOREIGN KEY (purchase_order_id) REFERENCES purchase_orders (id),
    CONSTRAINT fk_purch_planning_user FOREIGN KEY (processed_by) REFERENCES users (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
