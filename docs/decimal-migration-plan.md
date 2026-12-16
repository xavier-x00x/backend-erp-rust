# Rencana Migrasi Kuantitas INT ke Decimal

Tanggal audit: 2026-12-13. Aturan keras: `docs/parity.md` bagian 1.0.

## Aturan keras
- Kuantitas: `DECIMAL(15,3)` — tiga angka desimal.
- Persentase: `DECIMAL(5,2)` — dua angka desimal.
- Uang: `DECIMAL(19,2)` — dua angka desimal.
- Domain Rust `BigDecimal`; JSON berupa string; pembulatan half-up ke skala kolom.
- Uji penjaga: `crates/inventory/tests/number_scale_rule_db.rs`.

## Sudah selesai
- Migrasi `0033_quantity_scale_rule.sql` menyelaraskan semua kolom decimal yang
  sudah ada: kuantitas batch, item transfer, koreksi, pemusnahan, BOM, rencana
  produksi/transfer, dan `average_daily_sales` menjadi `DECIMAL(15,3)`; uang
  promosi `DECIMAL(19,4)` menjadi `DECIMAL(19,2)`.
- Migrasi `0034_purchasing_quantity_decimal.sql` mengubah semua kuantitas
  pembelian menjadi `DECIMAL(15,3)`: `goods_receipt_items.quantity` dan
  `rejected_quantity`, `purchase_order_items.quantity`,
  `purchase_invoice_items.quantity`, `purchase_return_items.quantity`,
  `product_suppliers` (`min_order_quantity`, `safety_stock_quantity`,
  `max_stock_quantity`), dan `purchase_order_plannings` (`current_stock`,
  `safety_stock`, `reorder_point`, `recommended_order_qty`, `order_qty`).
  Kode purchasing memakai `BigDecimal`; entri pembelian sudah dihapus dari
  `LEGACY_INT_QUANTITIES`.
- Migrasi `0035_sales_quantity_decimal.sql` mengubah kuantitas penjualan menjadi
  `DECIMAL(15,3)`: `pos_invoice_items.quantity`, `pos_return_items.quantity`,
  dan `store_product_assortments.display_facing_qty`. Kode sales memakai
  `BigDecimal` dan menulis kuantitas apa adanya ke `inventory_stocks`.
  Entri penjualan dan catalog sudah dihapus dari `LEGACY_INT_QUANTITIES`.
- `inventory_stocks.quantity` dan `reserved_qty`: `DECIMAL(15,3)` (`0030`).
- `production_batches`, `production_batch_outputs`, `stock_transfer_items`,
  `stock_adjustments`, `stock_disposals`, `product_compositions`, rencana:
  `DECIMAL(15,3)` (`0033`).
- `store_product_assortments.safety_stock_qty`, `reorder_point_qty`,
  `max_stock_qty`, `display_shelf_capacity`: `DECIMAL(15,3)`.
- Produksi: hasil dan pemakaian bahan masuk `inventory_stocks` (sumber kebenaran).
- Migrasi `0039_drop_products_stock_quantity.sql` menghapus kolom agregat
  `products.stock_quantity`. Port `StockRepository` dan perintah stok lama
  (`add_stock`, `reduce_stock`) dihapus. Semua modul sekarang memakai
  `inventory_stocks`.
- Migrasi `0040_promotion_usage_qty_decimal.sql` mengubah
  `promotion_usage_logs.qty_used` menjadi `DECIMAL(15,3)`. Domain, DTO, dan
  repository sales memakai `BigDecimal`; tidak ada lagi kolom `INT` kuantitas.

## Sisa kolom INT yang menyimpan kuantitas
Tidak ada lagi. Semua kolom kuantitas sudah `DECIMAL(15,3)`.

## Urutan migrasi yang disarankan
1. ~~Penerimaan dan pembelian~~ Selesai: migrasi `0034`, kode purchasing
   memakai `BigDecimal`.
2. ~~Penjualan POS~~ Selesai: migrasi `0035` untuk `pos_invoice_items`,
   `pos_return_items`, dan `store_product_assortments.display_facing_qty`;
   kode sales memakai `BigDecimal`.
3. ~~Agregat lama (`products.stock_quantity`)~~ Selesai: migrasi `0039`
   menghapus kolom dan port `StockRepository`, setelah pembelian dan POS pindah
   ke `inventory_stocks`.

## Rollback migrasi `0039`

Migrasi `0039_drop_products_stock_quantity.sql` menghapus kolom
`products.stock_quantity`. Karena kolomnya sudah tidak ada, rollback tidak bisa
hanya dengan `git revert`: data agregat lama harus dipulihkan dari backup.

Langkah aman sebelum migrasi dijalankan:

1. Ambil backup database: `mysqldump -h 127.0.0.1 -u root noto > noto_sebelum_0039.sql`.
2. Pastikan semua modul sudah pindah ke `inventory_stocks` (sudah terpenuhi).

Bila perlu kembali ke kode lama setelah `0039` diterapkan:

1. Jalankan kode lama (sebelum commit penghapusan port `StockRepository`).
2. Tambah ulang kolom:

```sql
ALTER TABLE products
    ADD COLUMN stock_quantity INT NOT NULL DEFAULT 0 AFTER cost_price;
```

3. Isi ulang dari stok per gudang bila dump tidak tersedia. Nilai lama adalah
   agregat tanpa dimensi gudang, jadi hasilnya pembulatan total per produk:

```sql
UPDATE products p
SET stock_quantity = COALESCE((
    SELECT ROUND(SUM(s.quantity)) FROM inventory_stocks s WHERE s.product_id = p.id
), 0);
```

4. Bila dump tersedia, nilai asli bisa diambil dari
   `noto_sebelum_0039.sql`: pulihkan kolom `stock_quantity` dari dump, atau
   pulihkan seluruh database lalu jalankan ulang migrasi setelah `0039`.

Catatan: data `inventory_stocks` tidak terpengaruh oleh `0039`; hanya kolom
agregat di `products` yang dihapus.

## Catatan penerapan
- Ikuti pola `0030`/`0031`: migrasi SQL baru, jangan ubah migrasi lama.
- Domain memakai `BigDecimal`; DTO JSON mengembalikan string.
- Pembulatan half-up pada skala kolom.
- Setelah migrasi modul, hapus entri terkait di `LEGACY_INT_QUANTITIES` pada
  `number_scale_rule_db.rs`.
- Jalankan `cargo fmt`, clippy, build, dan tes terkait sebelum commit.
