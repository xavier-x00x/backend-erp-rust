# Skema Database (schema.md)

## 1. Konvensi Skema

| Hal | Aturan | Alasan |
|---|---|---|
| Engine | `InnoDB` | Wajib untuk foreign key dan transaksi |
| Charset tabel | `utf8mb4` / `utf8mb4_0900_ai_ci` | Mendukung emoji & teks multibahasa |
| Primary key | `CHAR(36)` dengan charset `ascii` + collation `ascii_bin` | UUID v7 disimpan sebagai teks 36 karakter; `ascii_bin` membuat indeks lebih kecil dan perbandingan case-sensitive |
| UUID | Digenerate aplikasi: `Uuid::now_v7()` | Tidak ada fungsi UUID di MySQL; v7 terurut waktu sehingga ramah indeks |
| Uang | `DECIMAL(19,2)` | Presisi pasti, bukan float |
| Persen / rate | `DECIMAL(5,2)` | Contoh `11.00` |
| Boolean | `BOOLEAN` (alias `TINYINT(1)`) | Didukung driver sebagai `bool` |
| Waktu | `DATETIME(6)` | Tidak terkena batas tahun 2038 seperti `TIMESTAMP`, dan tidak dikonversi otomatis mengikuti zona waktu sesi |
| Tanggal saja | `DATE` | Untuk `issue_date`, `due_date`, periode laporan |
| Data fleksibel | `JSON` | Untuk snapshot laporan |
| Nama tabel | `snake_case`, jamak | Konsisten dengan konvensi SQL umum |
| Nama foreign key | `fk_<tabel_singkat>_<kolom>` | Memudahkan pembacaan error |
| Soft delete | Kolom `is_active` | Mengikuti perilaku implementasi Go; data tidak dihapus fisik |

### 1.1 Dua jebakan MySQL yang wajib dipahami

**Jebakan 1 — `REFERENCES` inline diabaikan.**
MySQL mem-parse `kolom CHAR(36) REFERENCES tabel(id)` tetapi **tidak membuat
foreign key**. Foreign key hanya terbentuk jika ditulis sebagai constraint
eksplisit:

```sql
-- SALAH: tidak membuat foreign key apa pun di MySQL
category_id CHAR(36) REFERENCES categories(id),

-- BENAR
category_id CHAR(36) NOT NULL,
CONSTRAINT fk_products_category FOREIGN KEY (category_id) REFERENCES categories(id)
```

**Jebakan 2 — charset kolom FK harus sama dengan kolom yang dirujuk.**
Semua kolom `CHAR(36)` pada dokumen ini memakai `CHARACTER SET ascii
COLLATE ascii_bin`. Jika satu kolom FK memakai charset berbeda, MySQL menolak
dengan error 3780 (`Referencing column ... and referenced column ... are
incompatible`). Karena itu, jangan menulis `CHAR(36)` tanpa charset pada kolom
yang menjadi foreign key.

### 1.2 Mengapa `DATETIME(6)` dan bukan `TIMESTAMP`

- `TIMESTAMP` berhenti pada `2038-01-19`. Kolom seperti `promotions.end_date`
  atau `user_sessions.expires_at` bisa melewati batas itu.
- `TIMESTAMP` dikonversi ke zona waktu sesi saat dibaca/ditulis. `DATETIME`
  tidak, sehingga nilai yang disimpan sama dengan yang dibaca.
- Presisi `(6)` = mikrodetik, cukup untuk audit dan aman untuk urutan kejadian.

Aplikasi **selalu** menyimpan waktu UTC (lihat `rules.md` bagian 7.4).

---

## 2. Urutan Pembuatan Tabel

Tabel harus dibuat sesuai urutan dependensi, jika tidak `FOREIGN KEY` gagal.
`0001_create_tables.sql` pada bagian 3 sudah mengikuti urutan ini.

```
users ─┬─ user_sessions
       ├─ stock_adjustments / stock_disposals / stock_opnames
       ├─ purchase_orders ─┬─ purchase_order_items
       │                   ├─ purchase_invoices ── purchase_invoice_items
       │                   └─ goods_receipts ──── goods_receipt_items
       ├─ journal_entries ─── journal_entry_lines
       ├─ financial_report_snapshots
       └─ pos_sessions ────── pos_invoices ──┬─ pos_invoice_items
                                             └─ pos_returns ── pos_return_items

roles ─── role_permissions ─── permissions

categories ─── products ─┬─ product_compositions (juga butuh uoms)
   brands ───────────────┘
uoms
taxes
price_lists ─── price_list_items ─── products

stores ─── warehouses ─┬─ stock_* / monthly_ap_balances
                       └─ goods_receipts
work_centers ─── production_batches

suppliers ─┬─ product_suppliers
           ├─ purchase_orders
           └─ purchase_invoices

chart_of_accounts ─┬─ account_mappings
                   └─ journal_entry_lines
payment_methods

customers ─┬─ pos_invoices
           └─ pos_returns
pos_registers ─── pos_sessions
promotions ─── promotions_products
sales_report_summaries
```

Ringkasan urutan eksekusi:

1. `users`, `roles`, `permissions`, `role_permissions`
2. `user_sessions`
3. `categories`, `brands`, `uoms`, `taxes`
4. `products`
5. `product_compositions`, `price_lists`, `price_list_items`
6. `stores`, `warehouses`, `work_centers`
7. `stock_adjustments`, `stock_disposals`, `stock_opnames`,
   `production_batches`, `monthly_ap_balances`
8. `suppliers`, `product_suppliers`
9. `purchase_orders`, `purchase_order_items`, `purchase_invoices`,
   `purchase_invoice_items`, `goods_receipts`, `goods_receipt_items`
10. `chart_of_accounts`, `account_mappings`, `payment_methods`
11. `journal_entries`, `journal_entry_lines`, `financial_report_snapshots`
12. `customers`, `pos_registers`, `pos_sessions`, `pos_invoices`,
    `pos_invoice_items`, `pos_returns`, `pos_return_items`
13. `promotions`, `promotions_products`, `sales_report_summaries`

---

## 3. `0001_create_tables.sql`

```sql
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
    -- PIN persetujuan (migration 0008); NULL berarti belum diatur.
    pin_hash      VARCHAR(255) NULL,
    -- Batas percobaan PIN salah (migration 0009): PIN dikunci sementara
    -- selama `pin_locked_until` masih di masa depan.
    pin_failed_attempts INT NOT NULL DEFAULT 0,
    pin_locked_until    DATETIME(6) NULL,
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
    -- Kolom stock_quantity dihapus oleh migrasi 0039; stok ada di inventory_stocks.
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

Catatan: migrasi `0042_purchase_order_notification.sql` menambah kolom
`notification_method` (`VARCHAR(20)`, default `EMAIL`), `notification_status`
(`VARCHAR(20)`, default `NONE`), dan `sent_at` (`DATETIME(6)`) pada
`purchase_orders` untuk alur notifikasi PO.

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
    end_cash         DECIMAL(19,2) NULL,
    cash_difference  DECIMAL(19,2) NULL,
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

Catatan: migrasi `0041_pos_invoice_void_audit.sql` menambah kolom `voided_by_id`
(`CHAR(36)` FK ke `users`), `void_reason` (`VARCHAR(255)`), dan `voided_at`
(`DATETIME(6)`) untuk jejak audit void.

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
```

---

## 4. `0002_add_indexes.sql`

InnoDB **otomatis** membuat indeks untuk kolom foreign key dan untuk setiap
`UNIQUE KEY`. Karena itu file ini **tidak** mengulang indeks tersebut; yang
ditambahkan hanya indeks untuk pola query nyata.

> Jangan menambahkan indeks baru tanpa query yang membutuhkannya. Setiap indeks
> memperlambat `INSERT`/`UPDATE` dan memakan disk.

```sql
-- ============================================================
-- 0002_add_indexes.sql
-- Indeks tambahan untuk query yang sering dipakai.
-- Indeks FK dan UNIQUE sudah dibuat otomatis oleh InnoDB.
-- ============================================================

-- Pencarian produk berdasarkan nama (prefix search)
CREATE INDEX idx_products_name ON products (name);

-- Daftar produk aktif per brand
CREATE INDEX idx_products_brand_active ON products (brand_id, is_active);

-- Riwayat stok per gudang dalam rentang tanggal
CREATE INDEX idx_stock_opnames_created ON stock_opnames (created_at);
CREATE INDEX idx_stock_adjustments_created ON stock_adjustments (created_at);
CREATE INDEX idx_stock_disposals_created ON stock_disposals (created_at);

-- Daftar invoice yang belum lunas (aging AP)
CREATE INDEX idx_purchase_invoices_unpaid ON purchase_invoices (status, paid_amount, due_date);

-- Jurnal yang belum diposting
CREATE INDEX idx_journal_entries_unposted ON journal_entries (posted, entry_date);

-- Penjualan per sesi POS untuk laporan Z
CREATE INDEX idx_pos_invoices_session_status ON pos_invoices (pos_session_id, status);

-- Retur per invoice asal
CREATE INDEX idx_pos_returns_status ON pos_returns (status, created_at);

-- Sesi POS yang masih terbuka
CREATE INDEX idx_pos_sessions_open ON pos_sessions (status, start_time);
```

Catatan: `CREATE INDEX` biasa akan gagal jika dijalankan dua kali. Jika perlu
menjalankan ulang, gunakan `DROP INDEX ... ON ...;` lebih dulu, atau periksa
`information_schema.statistics`:

```sql
SELECT index_name
FROM information_schema.statistics
WHERE table_schema = 'noto' AND table_name = 'products';
```

### 4.1 `0003_add_unique_indexes.sql`

Dua unique index yang dibutuhkan modul identity dan catalog:

```sql
CREATE UNIQUE INDEX uq_brands_name ON brands (name);
CREATE UNIQUE INDEX uq_user_sessions_token_hash ON user_sessions (token_hash);
```

- `brands.name` unik: nama brand duplikat harus dijawab `409`, bukan `201`.
  Collation tabel `utf8mb4_0900_ai_ci` membuat perbandingan tidak membedakan
  huruf besar/kecil, jadi `Kopi` dan `kopi` dianggap sama.
- `user_sessions.token_hash` unik: satu hash = satu sesi, dan logout mencari
  sesi lewat kolom ini.

MySQL tidak punya `CREATE INDEX IF NOT EXISTS`, jadi file itu membuat indeks
lewat prepared statement yang dicek dari `information_schema.statistics` agar
aman dijalankan ulang.

---

## 5. Pemetaan Tipe MySQL → Rust

| MySQL | Rust di model DB (`infrastructure/models.rs`) | Rust di domain | Catatan |
|---|---|---|---|
| `CHAR(36)` ascii | `String` | `uuid::Uuid` | Bind `id.to_string()`; baca `String` lalu `Uuid::parse_str` |
| `VARCHAR(n)`, `TEXT` | `String` | `String` | `TEXT` juga `String` di sqlx 0.9 |
| `DECIMAL(19,2)`, `DECIMAL(5,2)` | `bigdecimal::BigDecimal` | `BigDecimal` | Fitur sqlx `bigdecimal` |
| `INT` | `i32` | `i32` | |
| `TINYINT(1)` / `BOOLEAN` | `bool` | `bool` | |
| `DATETIME(6)` | `time::PrimitiveDateTime` | `jiff::Timestamp` | Konversi di mapper (`rules.md` 7.4) |
| `DATE` | `time::Date` | `jiff::civil::Date` | Konversi `Date::try_from` |
| `JSON` | `serde_json::Value` | Tipe domain khusus | Fitur sqlx `json` |
| `NULL` yang boleh kosong | `Option<T>` | `Option<T>` | |

Kolom hasil `GENERATED ALWAYS AS ... STORED` (contoh `stock_opnames.variance`)
**tidak boleh** di-`INSERT`/`UPDATE` dari aplikasi.

---

## 6. Data Awal (Seed)

Data minimal agar aplikasi bisa dipakai. Buat file terpisah
`migrations/0004_seed_core.sql` (bukan di dalam `0001`). Nomor `0003` sudah
dipakai oleh `0003_add_unique_indexes.sql`.

| Tabel | Isi minimal |
|---|---|
| `roles` | `admin`, `manager`, `cashier` |
| `permissions` | satu baris per endpoint yang dilindungi, format `modul.aksi` (mis. `catalog.product.create`) |
| `role_permissions` | `admin` mendapat semua permission |
| `users` | satu akun admin; `password_hash` bcrypt yang digenerate lewat CLI, bukan plain text |
| `uoms` | `PCS`, `BOX`, `KG`, `LTR` |
| `taxes` | `PPN11` dengan `rate = 11.00` |
| `payment_methods` | `CASH`, `TRANSFER`, `QRIS` |
| `pos_registers` | satu register default |
| `chart_of_accounts` | akun dasar: kas, bank, piutang, utang, persediaan, pendapatan, HPP, beban |

Isi `0004_seed_core.sql` (sudah dibuat):

- ID seed **tetap** (bukan UUID acak) berakhiran `0000-0000000000XX`, supaya
  mudah dirujuk ulang di dokumen dan test.
- Akun admin bawaan: `admin@noto.local` / `Admin#12345`, `role = admin`
  (role `admin` selalu lolos cek permission). **Ganti password sebelum dipakai
  di server sungguhan** lewat `PUT /api/v1/identity/me/password`.
- Permission yang di-seed hanya kode yang benar-benar dipakai middleware saat
  ini: `identity.user.read`, `identity.user.manage`, `identity.role.manage`.
  Tambah baris baru di file migrasi berikutnya setiap ada endpoint terlindungi
  baru.
- `role_permissions` mengisi role `admin` dengan semua permission yang ada
  (`INSERT IGNORE ... SELECT`), jadi permission baru otomatis ikut hanya saat
  file ini dijalankan pada database kosong.
- File memakai `INSERT IGNORE`: aman dijalankan ulang dan tidak menimpa data
  yang sudah ada.
- Hash password dibuat dengan `cargo run -q -p shared --example hash_password --
  'Admin#12345'`; pakai perintah itu untuk membuat hash password lain.

---

## 7. Cara Membuat dan Memverifikasi Database

> Ganti `-prootpassword` sesuai kredensial Anda. Bila user `root` tanpa
> password, pakai `--skip-password`.

```bash
# 1. Buat database (data lama: lewati langkah ini)
mysql -u root -prootpassword -e \
  "CREATE DATABASE IF NOT EXISTS noto CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci;"

# 2. Terapkan skema
mysql -u root -prootpassword noto < migrations/0001_create_tables.sql
mysql -u root -prootpassword noto < migrations/0002_add_indexes.sql
mysql -u root -prootpassword noto < migrations/0003_add_unique_indexes.sql
mysql -u root -prootpassword noto < migrations/0004_seed_core.sql   # data awal

# 3. Verifikasi jumlah tabel (harus 45)
mysql -u root -prootpassword -N -e \
  "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema='noto';"

# 4. Verifikasi foreign key terbentuk
mysql -u root -prootpassword -N -e \
  "SELECT COUNT(*) FROM information_schema.table_constraints
   WHERE table_schema='noto' AND constraint_type='FOREIGN KEY';"

# 5. Cek charset kolom id (harus ascii)
mysql -u root -prootpassword -N -e \
  "SELECT CHARACTER_SET_NAME FROM information_schema.columns
   WHERE table_schema='noto' AND table_name='products' AND column_name='id';"

# 6. Database test terpisah
mysql -u root -prootpassword -e \
  "CREATE DATABASE IF NOT EXISTS noto_test CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci;"
mysql -u root -prootpassword noto_test < migrations/0001_create_tables.sql
```

Jika langkah 3 menghasilkan angka berbeda, jangan lanjut. Periksa error yang
muncul saat langkah 2 — biasanya foreign key gagal karena urutan tabel salah
atau charset kolom tidak konsisten.

---

## 8. Aturan Perubahan Skema

1. Perubahan skema = file migrasi baru bernomor urut. File lama tidak diubah.
2. Kolom baru harus `NULL` atau punya `DEFAULT`, agar kode lama tetap jalan.
3. Menghapus kolom/tabel wajib lewat persetujuan di PR dan dicatat di sini.
4. Rename kolom harus disertai perubahan query di commit yang sama.
5. Setelah perubahan skema, perbarui tabel pemetaan pada bagian 5 bila ada tipe
   baru.
6. Setiap migrasi harus diuji pada salinan database `noto` sebelum dijalankan di
   database kerja.

---

## 9. Celah Skema yang Belum Didefinisikan

Tabel berikut dibutuhkan oleh fitur di `PRD.md` bagian 7 tetapi **belum** ada di
`0001_create_tables.sql`. Jangan mengarang kolom saat implementasi; sepakati
dulu bentuknya, lalu tambahkan sebagai `0004_...sql`.

| Kebutuhan | Modul | Usulan minimal |
|---|---|---|
| Saldo stok per gudang | inventory | `stock_balances(warehouse_id, product_id, quantity, updated_at)` dengan `UNIQUE(warehouse_id, product_id)` |
| Mutasi stok (buku besar stok) | inventory | `stock_movements(id, warehouse_id, product_id, quantity_delta, reference_type, reference_id, created_at)` |
| Transfer antar gudang | inventory | `stock_transfers` + `stock_transfer_items` |
| Poin / pengecualian customer | sales | `customer_points(customer_id, points, updated_at)`, `customer_exclusions(customer_id, product_id)` |
| Expense voucher | finance | `expense_vouchers(id, reference_number, account_id, amount, status, paid_at)` |
| Lampiran/gambar produk | catalog | `product_media(id, product_id, url, kind, sort_order)` |
| Audit log | shared | `audit_logs(id, user_id, module, action, entity_id, before_json, after_json, created_at)` |

Catatan penting: dulu `products.stock_quantity` menyimpan stok agregat tanpa
dimensi gudang. Kolom itu sudah dihapus lewat migrasi `0039`. Saldo per gudang
sekarang ada di `inventory_stocks` (migrasi `0030`).
