-- Samakan product_compositions dengan model Go:
-- parent_product_id, quantity desimal, scrap, work center, dan soft delete.
-- Rename kolom yang ikut foreign key harus INPLACE di MySQL 8.
ALTER TABLE product_compositions
    CHANGE COLUMN product_id parent_product_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    ALGORITHM=INPLACE,
    LOCK=NONE;

UPDATE product_compositions
SET uom_id = (SELECT id FROM uoms ORDER BY created_at ASC LIMIT 1)
WHERE uom_id IS NULL;

-- FK yang memakai uom_id harus dilepas sebelum nullability berubah.
ALTER TABLE product_compositions
    DROP FOREIGN KEY fk_pc_uom;

ALTER TABLE product_compositions
    MODIFY COLUMN quantity DECIMAL(10,2) NOT NULL DEFAULT 1.00,
    MODIFY COLUMN uom_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    ADD COLUMN scrap_percentage DECIMAL(5,2) NOT NULL DEFAULT 0.00 AFTER quantity,
    ADD COLUMN work_center_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL AFTER uom_id,
    ADD COLUMN deleted_at DATETIME(6) NULL AFTER updated_at,
    ADD KEY idx_product_compositions_parent_deleted (parent_product_id, deleted_at),
    ADD KEY idx_product_compositions_work_center (work_center_id),
    ADD CONSTRAINT fk_pc_uom FOREIGN KEY (uom_id) REFERENCES uoms (id),
    ADD CONSTRAINT fk_pc_work_center FOREIGN KEY (work_center_id) REFERENCES work_centers (id);
