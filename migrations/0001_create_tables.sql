-- ============================================================
-- 0001_create_tables.sql
-- Skema dasar MySQL 8 untuk aplikasi noto.
-- Jalankan: mysql -u root -p noto < migrations/0001_create_tables.sql
-- (password kosong: ganti -p dengan --skip-password)
-- ============================================================

SET NAMES utf8mb4;

-- ------------------------------------------------------------
-- Core: users, roles, permissions
-- ------------------------------------------------------------
CREATE TABLE IF NOT EXISTS users (
    id            CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    email         VARCHAR(255) NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    full_name     VARCHAR(255) NULL,
    is_active     BOOLEAN NOT NULL DEFAULT TRUE,
    role          VARCHAR(50) NOT NULL DEFAULT 'user',
    created_at    DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at    DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                                ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_users_email (email)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS roles (
    id          CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    name        VARCHAR(50) NOT NULL,
    description TEXT NULL,
    created_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                            ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_roles_name (name)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS permissions (
    id          CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    name        VARCHAR(100) NOT NULL,
    code        VARCHAR(100) NOT NULL,
    description TEXT NULL,
    created_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                            ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_permissions_name (name),
    UNIQUE KEY uq_permissions_code (code)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS role_permissions (
    role_id       CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    permission_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    PRIMARY KEY (role_id, permission_id),
    CONSTRAINT fk_rp_role FOREIGN KEY (role_id) REFERENCES roles (id)
        ON DELETE CASCADE,
    CONSTRAINT fk_rp_permission FOREIGN KEY (permission_id) REFERENCES permissions (id)
        ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS user_sessions (
    id         CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    user_id    CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    token_hash VARCHAR(255) NOT NULL,
    expires_at DATETIME(6) NOT NULL,
    revoked_at DATETIME(6) NULL,
    created_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    KEY idx_user_sessions_user (user_id),
    CONSTRAINT fk_user_sessions_user FOREIGN KEY (user_id) REFERENCES users (id)
        ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- ------------------------------------------------------------
-- Modul catalog
-- ------------------------------------------------------------
CREATE TABLE IF NOT EXISTS categories (
    id          CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    name        VARCHAR(255) NOT NULL,
    description TEXT NULL,
    parent_id   CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    is_active   BOOLEAN NOT NULL DEFAULT TRUE,
    sort_order  INT NOT NULL DEFAULT 0,
    created_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                            ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    KEY idx_categories_parent (parent_id),
    CONSTRAINT fk_categories_parent FOREIGN KEY (parent_id) REFERENCES categories (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS brands (
    id          CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    name        VARCHAR(255) NOT NULL,
    description TEXT NULL,
    is_active   BOOLEAN NOT NULL DEFAULT TRUE,
    created_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                            ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS uoms (
    id           CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    code         VARCHAR(50) NOT NULL,
    name         VARCHAR(100) NOT NULL,
    abbreviation VARCHAR(20) NULL,
    is_active    BOOLEAN NOT NULL DEFAULT TRUE,
    created_at   DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at   DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                             ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_uoms_code (code)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS taxes (
    id         CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    code       VARCHAR(50) NOT NULL,
    name       VARCHAR(255) NOT NULL,
    rate       DECIMAL(5,2) NOT NULL DEFAULT 0.00,
    is_active  BOOLEAN NOT NULL DEFAULT TRUE,
    created_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                           ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_taxes_code (code)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS products (
    id             CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    sku            VARCHAR(100) NOT NULL,
    name           VARCHAR(255) NOT NULL,
    description    TEXT NULL,
    category_id    CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    brand_id       CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    price          DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    cost_price     DECIMAL(19,2) NULL,
    stock_quantity INT NOT NULL DEFAULT 0,
    is_active      BOOLEAN NOT NULL DEFAULT TRUE,
    is_tracked     BOOLEAN NOT NULL DEFAULT TRUE,
    created_at     DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at     DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                               ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_products_sku (sku),
    KEY idx_products_category (category_id),
    KEY idx_products_brand (brand_id),
    KEY idx_products_active_category (is_active, category_id),
    CONSTRAINT fk_products_category FOREIGN KEY (category_id) REFERENCES categories (id),
    CONSTRAINT fk_products_brand FOREIGN KEY (brand_id) REFERENCES brands (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS product_compositions (
    id                   CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    product_id           CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    component_product_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    quantity             INT NOT NULL DEFAULT 1,
    uom_id               CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    created_at           DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at           DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                                     ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    KEY idx_product_compositions_product (product_id),
    KEY idx_product_compositions_component (component_product_id),
    CONSTRAINT fk_pc_product FOREIGN KEY (product_id) REFERENCES products (id)
        ON DELETE CASCADE,
    CONSTRAINT fk_pc_component FOREIGN KEY (component_product_id) REFERENCES products (id),
    CONSTRAINT fk_pc_uom FOREIGN KEY (uom_id) REFERENCES uoms (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS price_lists (
    id          CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    name        VARCHAR(255) NOT NULL,
    description TEXT NULL,
    is_active   BOOLEAN NOT NULL DEFAULT TRUE,
    starts_at   DATETIME(6) NULL,
    ends_at     DATETIME(6) NULL,
    created_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                            ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS price_list_items (
    id            CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    price_list_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    product_id    CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    price         DECIMAL(19,2) NOT NULL,
    valid_from    DATETIME(6) NULL,
    valid_until   DATETIME(6) NULL,
    created_at    DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    KEY idx_price_list_items_product (product_id),
    CONSTRAINT fk_pli_price_list FOREIGN KEY (price_list_id) REFERENCES price_lists (id)
        ON DELETE CASCADE,
    CONSTRAINT fk_pli_product FOREIGN KEY (product_id) REFERENCES products (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- ------------------------------------------------------------
-- Modul inventory
-- ------------------------------------------------------------
CREATE TABLE IF NOT EXISTS stores (
    id         CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    name       VARCHAR(255) NOT NULL,
    code       VARCHAR(100) NOT NULL,
    address    TEXT NULL,
    is_active  BOOLEAN NOT NULL DEFAULT TRUE,
    created_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                           ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_stores_code (code)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS warehouses (
    id         CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    name       VARCHAR(255) NOT NULL,
    code       VARCHAR(100) NOT NULL,
    store_id   CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    is_active  BOOLEAN NOT NULL DEFAULT TRUE,
    created_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                           ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_warehouses_code (code),
    KEY idx_warehouses_store (store_id),
    CONSTRAINT fk_warehouses_store FOREIGN KEY (store_id) REFERENCES stores (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS work_centers (
    id          CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    name        VARCHAR(255) NOT NULL,
    code        VARCHAR(100) NOT NULL,
    description TEXT NULL,
    is_active   BOOLEAN NOT NULL DEFAULT TRUE,
    created_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                            ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_work_centers_code (code)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS stock_adjustments (
    id               CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    warehouse_id     CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    product_id       CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    quantity         INT NOT NULL,
    reason           VARCHAR(100) NOT NULL,
    reference_number VARCHAR(100) NULL,
    adjusted_by      CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    notes            TEXT NULL,
    created_at       DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    KEY idx_stock_adjustments_wh_product (warehouse_id, product_id, created_at),
    CONSTRAINT fk_stock_adjustments_wh FOREIGN KEY (warehouse_id) REFERENCES warehouses (id),
    CONSTRAINT fk_stock_adjustments_product FOREIGN KEY (product_id) REFERENCES products (id),
    CONSTRAINT fk_stock_adjustments_user FOREIGN KEY (adjusted_by) REFERENCES users (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS stock_disposals (
    id               CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    warehouse_id     CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    product_id       CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    quantity         INT NOT NULL,
    reason           VARCHAR(100) NOT NULL,
    reference_number VARCHAR(100) NULL,
    disposed_by      CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    notes            TEXT NULL,
    created_at       DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    KEY idx_stock_disposals_wh_product (warehouse_id, product_id, created_at),
    CONSTRAINT fk_stock_disposals_wh FOREIGN KEY (warehouse_id) REFERENCES warehouses (id),
    CONSTRAINT fk_stock_disposals_product FOREIGN KEY (product_id) REFERENCES products (id),
    CONSTRAINT fk_stock_disposals_user FOREIGN KEY (disposed_by) REFERENCES users (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS stock_opnames (
    id             CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    warehouse_id   CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    product_id     CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    physical_count INT NOT NULL,
    system_count   INT NOT NULL,
    variance       INT GENERATED ALWAYS AS (physical_count - system_count) STORED,
    checked_by     CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    status         VARCHAR(50) NOT NULL DEFAULT 'pending',
    notes          TEXT NULL,
    created_at     DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    KEY idx_stock_opnames_wh_product (warehouse_id, product_id, created_at),
    CONSTRAINT fk_stock_opnames_wh FOREIGN KEY (warehouse_id) REFERENCES warehouses (id),
    CONSTRAINT fk_stock_opnames_product FOREIGN KEY (product_id) REFERENCES products (id),
    CONSTRAINT fk_stock_opnames_user FOREIGN KEY (checked_by) REFERENCES users (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS production_batches (
    id                CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    product_id        CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    batch_number      VARCHAR(100) NOT NULL,
    quantity_planned  INT NOT NULL,
    quantity_produced INT NOT NULL DEFAULT 0,
    start_date        DATETIME(6) NULL,
    end_date          DATETIME(6) NULL,
    status            VARCHAR(50) NOT NULL DEFAULT 'planned',
    work_center_id    CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    created_at        DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_production_batches_number (batch_number),
    KEY idx_production_batches_product (product_id, status),
    CONSTRAINT fk_production_batches_product FOREIGN KEY (product_id) REFERENCES products (id),
    CONSTRAINT fk_production_batches_wc FOREIGN KEY (work_center_id) REFERENCES work_centers (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS monthly_ap_balances (
    id               CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    warehouse_id     CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    month            DATE NOT NULL,
    total_amount     DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    paid_amount      DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    remaining_amount DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    created_at       DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at       DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                              ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_monthly_ap_wh_month (warehouse_id, month),
    CONSTRAINT fk_monthly_ap_wh FOREIGN KEY (warehouse_id) REFERENCES warehouses (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- ------------------------------------------------------------
-- Modul purchasing
-- ------------------------------------------------------------
CREATE TABLE IF NOT EXISTS suppliers (
    id             CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    name           VARCHAR(255) NOT NULL,
    code           VARCHAR(100) NOT NULL,
    contact_person VARCHAR(255) NULL,
    email          VARCHAR(255) NULL,
    phone          VARCHAR(50) NULL,
    address        TEXT NULL,
    is_active      BOOLEAN NOT NULL DEFAULT TRUE,
    created_at     DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at     DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                               ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_suppliers_code (code)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS product_suppliers (
    id                CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    product_id        CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    supplier_id       CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    lead_time_days    INT NOT NULL DEFAULT 7,
    min_order_quantity INT NOT NULL DEFAULT 1,
    preferred_price   DECIMAL(19,2) NULL,
    is_active         BOOLEAN NOT NULL DEFAULT TRUE,
    created_at        DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at        DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                                ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_product_suppliers (product_id, supplier_id),
    KEY idx_product_suppliers_supplier (supplier_id),
    CONSTRAINT fk_ps_product FOREIGN KEY (product_id) REFERENCES products (id),
    CONSTRAINT fk_ps_supplier FOREIGN KEY (supplier_id) REFERENCES suppliers (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS purchase_orders (
    id               CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    supplier_id      CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    reference_number VARCHAR(100) NOT NULL,
    status           VARCHAR(50) NOT NULL DEFAULT 'draft',
    total_amount     DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    tax_amount       DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    discount_amount  DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    notes            TEXT NULL,
    created_by       CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    approved_by      CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    approved_at      DATETIME(6) NULL,
    expected_delivery DATE NULL,
    created_at       DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at       DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                               ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_purchase_orders_ref (reference_number),
    KEY idx_purchase_orders_supplier (supplier_id, status),
    KEY idx_purchase_orders_created (created_at),
    CONSTRAINT fk_po_supplier FOREIGN KEY (supplier_id) REFERENCES suppliers (id),
    CONSTRAINT fk_po_created_by FOREIGN KEY (created_by) REFERENCES users (id),
    CONSTRAINT fk_po_approved_by FOREIGN KEY (approved_by) REFERENCES users (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS purchase_order_items (
    id                CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    purchase_order_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    product_id        CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    quantity          INT NOT NULL,
    unit_price        DECIMAL(19,2) NOT NULL,
    discount_percent  DECIMAL(5,2) NOT NULL DEFAULT 0.00,
    tax_rate          DECIMAL(5,2) NOT NULL DEFAULT 0.00,
    total_price       DECIMAL(19,2) NOT NULL,
    PRIMARY KEY (id),
    KEY idx_purchase_order_items_po (purchase_order_id),
    KEY idx_purchase_order_items_product (product_id),
    CONSTRAINT fk_poi_po FOREIGN KEY (purchase_order_id) REFERENCES purchase_orders (id)
        ON DELETE CASCADE,
    CONSTRAINT fk_poi_product FOREIGN KEY (product_id) REFERENCES products (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS purchase_invoices (
    id                CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    purchase_order_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    supplier_id       CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    invoice_number    VARCHAR(100) NOT NULL,
    issue_date        DATE NOT NULL,
    due_date          DATE NULL,
    status            VARCHAR(50) NOT NULL DEFAULT 'pending',
    total_amount      DECIMAL(19,2) NOT NULL,
    tax_amount        DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    paid_amount       DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    payment_method    VARCHAR(50) NULL,
    paid_at           DATETIME(6) NULL,
    notes             TEXT NULL,
    created_by        CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    created_at        DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at        DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                                ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_purchase_invoices_number (invoice_number),
    KEY idx_purchase_invoices_po (purchase_order_id),
    KEY idx_purchase_invoices_aging (status, due_date),
    CONSTRAINT fk_pi_po FOREIGN KEY (purchase_order_id) REFERENCES purchase_orders (id),
    CONSTRAINT fk_pi_supplier FOREIGN KEY (supplier_id) REFERENCES suppliers (id),
    CONSTRAINT fk_pi_created_by FOREIGN KEY (created_by) REFERENCES users (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS purchase_invoice_items (
    id                  CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    purchase_invoice_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    product_id          CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    quantity            INT NOT NULL,
    unit_price          DECIMAL(19,2) NOT NULL,
    total_price         DECIMAL(19,2) NOT NULL,
    PRIMARY KEY (id),
    KEY idx_purchase_invoice_items_invoice (purchase_invoice_id),
    CONSTRAINT fk_pii_invoice FOREIGN KEY (purchase_invoice_id) REFERENCES purchase_invoices (id)
        ON DELETE CASCADE,
    CONSTRAINT fk_pii_product FOREIGN KEY (product_id) REFERENCES products (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS goods_receipts (
    id                CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    purchase_order_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    reference_number  VARCHAR(100) NOT NULL,
    warehouse_id      CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    received_by       CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    status            VARCHAR(50) NOT NULL DEFAULT 'pending',
    notes             TEXT NULL,
    received_at       DATETIME(6) NULL,
    created_at        DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_goods_receipts_ref (reference_number),
    KEY idx_goods_receipts_po (purchase_order_id),
    KEY idx_goods_receipts_wh (warehouse_id),
    CONSTRAINT fk_gr_po FOREIGN KEY (purchase_order_id) REFERENCES purchase_orders (id),
    CONSTRAINT fk_gr_wh FOREIGN KEY (warehouse_id) REFERENCES warehouses (id),
    CONSTRAINT fk_gr_user FOREIGN KEY (received_by) REFERENCES users (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS goods_receipt_items (
    id               CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    goods_receipt_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    product_id       CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    quantity         INT NOT NULL,
    unit_price       DECIMAL(19,2) NOT NULL,
    total_price      DECIMAL(19,2) NOT NULL,
    PRIMARY KEY (id),
    KEY idx_goods_receipt_items_receipt (goods_receipt_id),
    CONSTRAINT fk_gri_receipt FOREIGN KEY (goods_receipt_id) REFERENCES goods_receipts (id)
        ON DELETE CASCADE,
    CONSTRAINT fk_gri_product FOREIGN KEY (product_id) REFERENCES products (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- ------------------------------------------------------------
-- Modul finance
-- ------------------------------------------------------------
CREATE TABLE IF NOT EXISTS chart_of_accounts (
    id         CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    code       VARCHAR(50) NOT NULL,
    name       VARCHAR(255) NOT NULL,
    type       VARCHAR(50) NOT NULL COMMENT 'Asset, Liability, Equity, Revenue, Expense',
    parent_id  CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    is_active  BOOLEAN NOT NULL DEFAULT TRUE,
    created_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                           ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_coa_code (code),
    KEY idx_coa_parent (parent_id),
    KEY idx_coa_type (type),
    CONSTRAINT fk_coa_parent FOREIGN KEY (parent_id) REFERENCES chart_of_accounts (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS account_mappings (
    id              CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    from_account_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    to_account_id   CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    description     TEXT NULL,
    is_active       BOOLEAN NOT NULL DEFAULT TRUE,
    created_at      DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    KEY idx_account_mappings_from (from_account_id),
    KEY idx_account_mappings_to (to_account_id),
    CONSTRAINT fk_am_from FOREIGN KEY (from_account_id) REFERENCES chart_of_accounts (id),
    CONSTRAINT fk_am_to FOREIGN KEY (to_account_id) REFERENCES chart_of_accounts (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS payment_methods (
    id          CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    code        VARCHAR(50) NOT NULL,
    name        VARCHAR(255) NOT NULL,
    description TEXT NULL,
    is_active   BOOLEAN NOT NULL DEFAULT TRUE,
    created_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                            ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_payment_methods_code (code)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS journal_entries (
    id               CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    reference_number VARCHAR(100) NOT NULL,
    description      TEXT NULL,
    entry_date       DATE NOT NULL,
    posted           BOOLEAN NOT NULL DEFAULT FALSE,
    created_by       CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    posted_at        DATETIME(6) NULL,
    notes            TEXT NULL,
    created_at       DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at       DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                               ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_journal_entries_ref (reference_number),
    KEY idx_journal_entries_date (entry_date, posted),
    CONSTRAINT fk_je_created_by FOREIGN KEY (created_by) REFERENCES users (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS journal_entry_lines (
    id              CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    journal_entry_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    account_id      CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    debit           DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    credit          DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    description     TEXT NULL,
    line_order      INT NOT NULL DEFAULT 0,
    PRIMARY KEY (id),
    KEY idx_journal_entry_lines_entry (journal_entry_id),
    KEY idx_journal_entry_lines_account (account_id),
    CONSTRAINT fk_jel_entry FOREIGN KEY (journal_entry_id) REFERENCES journal_entries (id)
        ON DELETE CASCADE,
    CONSTRAINT fk_jel_account FOREIGN KEY (account_id) REFERENCES chart_of_accounts (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS financial_report_snapshots (
    id           CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    report_type  VARCHAR(50) NOT NULL COMMENT 'balance_sheet, pnl, trial_balance, general_ledger',
    period_start DATE NOT NULL,
    period_end   DATE NOT NULL,
    generated_by CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    generated_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    data         JSON NOT NULL,
    PRIMARY KEY (id),
    KEY idx_frs_type_period (report_type, period_start, period_end),
    CONSTRAINT fk_frs_user FOREIGN KEY (generated_by) REFERENCES users (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- ------------------------------------------------------------
-- Modul sales
-- ------------------------------------------------------------
CREATE TABLE IF NOT EXISTS customers (
    id         CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    code       VARCHAR(100) NOT NULL,
    name       VARCHAR(255) NOT NULL,
    email      VARCHAR(255) NULL,
    phone      VARCHAR(50) NULL,
    address    TEXT NULL,
    tax_id     VARCHAR(100) NULL,
    is_active  BOOLEAN NOT NULL DEFAULT TRUE,
    created_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                           ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_customers_code (code),
    KEY idx_customers_name (name)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS pos_registers (
    id            CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    name          VARCHAR(255) NOT NULL,
    code          VARCHAR(100) NOT NULL,
    status        VARCHAR(50) NOT NULL DEFAULT 'active',
    starting_cash DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    created_at    DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at    DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                             ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_pos_registers_code (code)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS pos_sessions (
    id               CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    pos_register_id  CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    user_id          CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    start_time       DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    end_time         DATETIME(6) NULL,
    start_cash       DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    expected_cash    DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    status           VARCHAR(50) NOT NULL DEFAULT 'open',
    z_report_generated BOOLEAN NOT NULL DEFAULT FALSE,
    created_at       DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    KEY idx_pos_sessions_register (pos_register_id, status),
    KEY idx_pos_sessions_user (user_id),
    CONSTRAINT fk_pos_sessions_register FOREIGN KEY (pos_register_id) REFERENCES pos_registers (id),
    CONSTRAINT fk_pos_sessions_user FOREIGN KEY (user_id) REFERENCES users (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS pos_invoices (
    id                CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    pos_session_id    CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    customer_id       CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    server_user_id    CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    subtotal          DECIMAL(19,2) NOT NULL,
    discount_amount   DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    tax_amount        DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    total_amount      DECIMAL(19,2) NOT NULL,
    payment_method    VARCHAR(50) NULL,
    status            VARCHAR(50) NOT NULL DEFAULT 'open',
    is_z_closed       BOOLEAN NOT NULL DEFAULT FALSE,
    created_at        DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    KEY idx_pos_invoices_session (pos_session_id),
    KEY idx_pos_invoices_customer (customer_id),
    KEY idx_pos_invoices_created (created_at),
    CONSTRAINT fk_pos_invoices_session FOREIGN KEY (pos_session_id) REFERENCES pos_sessions (id),
    CONSTRAINT fk_pos_invoices_customer FOREIGN KEY (customer_id) REFERENCES customers (id),
    CONSTRAINT fk_pos_invoices_user FOREIGN KEY (server_user_id) REFERENCES users (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS pos_invoice_items (
    id            CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    pos_invoice_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    product_id    CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    quantity      INT NOT NULL,
    unit_price    DECIMAL(19,2) NOT NULL,
    total_price   DECIMAL(19,2) NOT NULL,
    PRIMARY KEY (id),
    KEY idx_pos_invoice_items_invoice (pos_invoice_id),
    KEY idx_pos_invoice_items_product (product_id),
    CONSTRAINT fk_posii_invoice FOREIGN KEY (pos_invoice_id) REFERENCES pos_invoices (id)
        ON DELETE CASCADE,
    CONSTRAINT fk_posii_product FOREIGN KEY (product_id) REFERENCES products (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS pos_returns (
    id             CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    pos_session_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    customer_id    CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    pos_invoice_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    reason         TEXT NULL,
    total_amount   DECIMAL(19,2) NOT NULL,
    status         VARCHAR(50) NOT NULL DEFAULT 'pending',
    created_at     DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    KEY idx_pos_returns_session (pos_session_id),
    KEY idx_pos_returns_invoice (pos_invoice_id),
    CONSTRAINT fk_pos_returns_session FOREIGN KEY (pos_session_id) REFERENCES pos_sessions (id),
    CONSTRAINT fk_pos_returns_customer FOREIGN KEY (customer_id) REFERENCES customers (id),
    CONSTRAINT fk_pos_returns_invoice FOREIGN KEY (pos_invoice_id) REFERENCES pos_invoices (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS pos_return_items (
    id            CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    pos_return_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    product_id    CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    quantity      INT NOT NULL,
    refund_amount DECIMAL(19,2) NOT NULL,
    PRIMARY KEY (id),
    KEY idx_pos_return_items_return (pos_return_id),
    CONSTRAINT fk_pri_return FOREIGN KEY (pos_return_id) REFERENCES pos_returns (id)
        ON DELETE CASCADE,
    CONSTRAINT fk_pri_product FOREIGN KEY (product_id) REFERENCES products (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS promotions (
    id          CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    code        VARCHAR(100) NOT NULL,
    name        VARCHAR(255) NOT NULL,
    description TEXT NULL,
    type        VARCHAR(50) NOT NULL COMMENT 'percentage, fixed_amount, buy_x_get_y',
    value       DECIMAL(19,2) NOT NULL,
    start_date  DATETIME(6) NOT NULL,
    end_date    DATETIME(6) NOT NULL,
    is_active   BOOLEAN NOT NULL DEFAULT TRUE,
    usage_limit INT NULL,
    times_used  INT NOT NULL DEFAULT 0,
    created_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                            ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_promotions_code (code),
    KEY idx_promotions_period (is_active, start_date, end_date)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS promotions_products (
    promotion_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    product_id   CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    PRIMARY KEY (promotion_id, product_id),
    KEY idx_promotions_products_product (product_id),
    CONSTRAINT fk_pp_promotion FOREIGN KEY (promotion_id) REFERENCES promotions (id)
        ON DELETE CASCADE,
    CONSTRAINT fk_pp_product FOREIGN KEY (product_id) REFERENCES products (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS sales_report_summaries (
    id                 CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    period_start       DATE NOT NULL,
    period_end         DATE NOT NULL,
    total_sales        DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    total_tax          DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    total_refunds      DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    net_sales          DECIMAL(19,2) NOT NULL DEFAULT 0.00,
    total_transactions INT NOT NULL DEFAULT 0,
    generated_at       DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_sales_report_period (period_start, period_end)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
