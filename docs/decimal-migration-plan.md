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
  `BigDecimal`; kuantitas pecahan dibulatkan half-up ke `i32` hanya saat
  memanggil perintah stok inventory lama (`crates/sales/src/stock_units.rs`).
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

## Sisa kolom INT yang menyimpan kuantitas
Semua harus menjadi `DECIMAL(15,3)`.

| Tabel | Kolom | Modul Rust | Catatan |
|---|---|---|---|
| `promotion_usage_logs` | `qty_used` | sales | Penghitung pemakaian. Akan diubah ke `DECIMAL(15,3)` (P3 butir 8). |

## Urutan migrasi yang disarankan
1. ~~Penerimaan dan pembelian~~ Selesai: migrasi `0034`, kode purchasing
   memakai `BigDecimal`.
2. ~~Penjualan POS~~ Selesai: migrasi `0035` untuk `pos_invoice_items`,
   `pos_return_items`, dan `store_product_assortments.display_facing_qty`;
   kode sales memakai `BigDecimal`.
3. ~~Agregat lama (`products.stock_quantity`)~~ Selesai: migrasi `0039`
   menghapus kolom dan port `StockRepository`, setelah pembelian dan POS pindah
   ke `inventory_stocks`.

## Catatan penerapan
- Ikuti pola `0030`/`0031`: migrasi SQL baru, jangan ubah migrasi lama.
- Domain memakai `BigDecimal`; DTO JSON mengembalikan string.
- Pembulatan half-up pada skala kolom.
- Setelah migrasi modul, hapus entri terkait di `LEGACY_INT_QUANTITIES` pada
  `number_scale_rule_db.rs`.
- Jalankan `cargo fmt`, clippy, build, dan tes terkait sebelum commit.
