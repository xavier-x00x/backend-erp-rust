-- Tabel pengecualian poin loyalitas: produk/kategori yang tidak mendapat poin.
CREATE TABLE IF NOT EXISTS loyalty_point_exclusions (
    id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    store_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    store_name VARCHAR(150) NULL,
    target_type VARCHAR(20) NOT NULL,
    target_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    target_name VARCHAR(255) NULL,
    reason VARCHAR(255) NULL,
    is_active TINYINT(1) NOT NULL DEFAULT 1,
    created_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6) ON UPDATE CURRENT_TIMESTAMP(6),
    deleted_at DATETIME(6) NULL,
    PRIMARY KEY (id),
    KEY idx_lpe_store (store_id),
    KEY idx_lpe_target (target_type, target_id),
    KEY idx_lpe_active (is_active)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
