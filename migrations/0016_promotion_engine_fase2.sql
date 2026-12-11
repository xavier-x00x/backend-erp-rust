-- Fase 2: Promotion Engine (kampanye + condition + reward)

ALTER TABLE promotions
    ADD COLUMN priority INT NOT NULL DEFAULT 0,
    ADD COLUMN is_stackable BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN apply_multiple BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN max_applications INT NULL,
    ADD COLUMN limit_per_customer INT NULL,
    ADD COLUMN limit_reset_period VARCHAR(20) NULL,
    ADD COLUMN sponsor_supplier_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    ADD COLUMN supplier_funding_pct DECIMAL(5,2) NOT NULL DEFAULT 0.00,
    ADD CONSTRAINT fk_promotions_sponsor_supplier
        FOREIGN KEY (sponsor_supplier_id) REFERENCES suppliers (id);

CREATE TABLE IF NOT EXISTS promotion_conditions (
    id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    promotion_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    condition_type VARCHAR(30) NOT NULL,
    target_type VARCHAR(30) NOT NULL,
    target_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    required_value DECIMAL(19,4) NOT NULL,
    PRIMARY KEY (id),
    KEY idx_pc_promotion (promotion_id),
    CONSTRAINT fk_pc_promotion FOREIGN KEY (promotion_id) REFERENCES promotions (id)
        ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS promotion_rewards (
    id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    promotion_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    reward_type VARCHAR(30) NOT NULL,
    target_type VARCHAR(30) NOT NULL,
    target_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    reward_value DECIMAL(19,4) NOT NULL,
    max_discount_amount DECIMAL(19,4) NULL,
    limit_per_customer INT NULL,
    PRIMARY KEY (id),
    KEY idx_pr_promotion (promotion_id),
    CONSTRAINT fk_pr_promotion FOREIGN KEY (promotion_id) REFERENCES promotions (id)
        ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS promotion_target_items (
    id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    promotion_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    product_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    is_condition BOOLEAN NOT NULL,
    PRIMARY KEY (id),
    KEY idx_pti_promotion (promotion_id),
    CONSTRAINT fk_pti_promotion FOREIGN KEY (promotion_id) REFERENCES promotions (id)
        ON DELETE CASCADE,
    CONSTRAINT fk_pti_product FOREIGN KEY (product_id) REFERENCES products (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS promotion_usage_logs (
    id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    promotion_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    customer_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    product_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    usage_date DATE NOT NULL,
    qty_used INT NOT NULL DEFAULT 0,
    PRIMARY KEY (id),
    KEY idx_pul_promotion_customer (promotion_id, customer_id, usage_date),
    CONSTRAINT fk_pul_promotion FOREIGN KEY (promotion_id) REFERENCES promotions (id)
        ON DELETE CASCADE,
    CONSTRAINT fk_pul_customer FOREIGN KEY (customer_id) REFERENCES customers (id),
    CONSTRAINT fk_pul_product FOREIGN KEY (product_id) REFERENCES products (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS sales_item_promotions (
    id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    pos_invoice_item_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    promotion_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    discount_amount DECIMAL(19,4) NOT NULL,
    store_burden DECIMAL(19,4) NOT NULL,
    supplier_burden DECIMAL(19,4) NOT NULL,
    PRIMARY KEY (id),
    KEY idx_sip_item (pos_invoice_item_id),
    KEY idx_sip_promotion (promotion_id),
    CONSTRAINT fk_sip_item FOREIGN KEY (pos_invoice_item_id) REFERENCES pos_invoice_items (id)
        ON DELETE CASCADE,
    CONSTRAINT fk_sip_promotion FOREIGN KEY (promotion_id) REFERENCES promotions (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;