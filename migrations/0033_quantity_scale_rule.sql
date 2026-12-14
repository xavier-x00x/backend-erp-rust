-- Aturan keras angka: kuantitas DECIMAL(15,3), persentase DECIMAL(5,2), uang DECIMAL(19,2).
-- Migrasi ini menyelaraskan kolom decimal yang sudah ada; kolom kuantitas INT
-- dimigrasikan per modul (lihat docs/decimal-migration-plan.md).

-- FK dimatikan selama ALTER: data uji bisa berisi baris yatim setelah
-- penghapusan dengan FK dimatikan. Nyalakan lagi di akhir berkas.
SET FOREIGN_KEY_CHECKS = 0;

ALTER TABLE production_batches
    MODIFY COLUMN quantity_planned DECIMAL(15,3) NOT NULL,
    MODIFY COLUMN quantity_produced DECIMAL(15,3) NOT NULL DEFAULT 0;

ALTER TABLE production_batch_outputs
    MODIFY COLUMN planned_qty DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN actual_qty DECIMAL(15,3) NOT NULL DEFAULT 0;

ALTER TABLE stock_transfer_items
    MODIFY COLUMN qty_requested DECIMAL(15,3) NOT NULL,
    MODIFY COLUMN qty_sent DECIMAL(15,3) NOT NULL,
    MODIFY COLUMN qty_received DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN qty_damaged DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN qty_lost DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN qty_over DECIMAL(15,3) NOT NULL DEFAULT 0;

ALTER TABLE stock_adjustments
    MODIFY COLUMN quantity DECIMAL(15,3) NOT NULL;

ALTER TABLE stock_disposals
    MODIFY COLUMN quantity DECIMAL(15,3) NOT NULL;

ALTER TABLE product_compositions
    MODIFY COLUMN quantity DECIMAL(15,3) NOT NULL DEFAULT 1.000;

ALTER TABLE production_plans
    MODIFY COLUMN current_stock DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN safety_stock DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN dynamic_safety_stock DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN max_stock_qty DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN reorder_point DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN average_daily_sales DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN lead_time_demand DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN recommended_produce_qty DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN produce_qty DECIMAL(15,3) NOT NULL DEFAULT 0;

ALTER TABLE stock_transfer_plannings
    MODIFY COLUMN current_stock DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN safety_stock DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN dynamic_safety_stock DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN max_stock_qty DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN reorder_point DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN average_daily_sales DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN lead_time_demand DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN dc_available_stock DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN dc_deficit_qty DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN recommended_transfer_qty DECIMAL(15,3) NOT NULL DEFAULT 0,
    MODIFY COLUMN transfer_qty DECIMAL(15,3) NOT NULL DEFAULT 0;

ALTER TABLE store_product_assortments
    MODIFY COLUMN average_daily_sales DECIMAL(15,3) NOT NULL DEFAULT 0;

ALTER TABLE product_suppliers
    MODIFY COLUMN average_daily_sales DECIMAL(15,3) NOT NULL DEFAULT 0;

ALTER TABLE purchase_order_plannings
    MODIFY COLUMN average_daily_sales DECIMAL(15,3) NOT NULL DEFAULT 0;

-- Uang: semua kolom uang memakai dua angka desimal.
ALTER TABLE promotion_conditions
    MODIFY COLUMN required_value DECIMAL(19,2) NOT NULL;

ALTER TABLE promotion_rewards
    MODIFY COLUMN reward_value DECIMAL(19,2) NOT NULL,
    MODIFY COLUMN max_discount_amount DECIMAL(19,2) NULL;

ALTER TABLE sales_item_promotions
    MODIFY COLUMN discount_amount DECIMAL(19,2) NOT NULL,
    MODIFY COLUMN store_burden DECIMAL(19,2) NOT NULL,
    MODIFY COLUMN supplier_burden DECIMAL(19,2) NOT NULL;

SET FOREIGN_KEY_CHECKS = 1;
