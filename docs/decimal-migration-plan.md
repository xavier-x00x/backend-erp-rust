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
- `inventory_stocks.quantity` dan `reserved_qty`: `DECIMAL(15,3)` (`0030`).
- `production_batches`, `production_batch_outputs`, `stock_transfer_items`,
  `stock_adjustments`, `stock_disposals`, `product_compositions`, rencana:
  `DECIMAL(15,3)` (`0033`).
- `store_product_assortments.safety_stock_qty`, `reorder_point_qty`,
  `max_stock_qty`, `display_shelf_capacity`: `DECIMAL(15,3)`.
- Produksi: hasil dan pemakaian bahan masuk `inventory_stocks` (sumber kebenaran).

## Sisa kolom INT yang menyimpan kuantitas
Semua harus menjadi `DECIMAL(15,3)`.

| Tabel | Kolom | Modul Rust | Catatan |
|---|---|---|---|
| `products` | `stock_quantity` | inventory | Agregat lama. Tetap INT sampai dihapus (tahap terakhir). |
| `goods_receipt_items` | `quantity`, `rejected_quantity` | purchasing | Jumlah diterima. |
| `purchase_order_items` | `quantity` | purchasing | Jumlah pesan. |
| `purchase_invoice_items` | `quantity` | purchasing | Jumlah ditagih. |
| `purchase_return_items` | `quantity` | purchasing | Jumlah retur. |
| `product_suppliers` | `min_order_quantity`, `safety_stock_quantity`, `max_stock_quantity` | purchasing | MOQ dan parameter stok. |
| `purchase_order_plannings` | `current_stock`, `safety_stock`, `recommended_order_qty`, `order_qty` | purchasing | Angka rencana. |
| `store_product_assortments` | `display_facing_qty` | catalog/store | Kuantitas facing. |
| `pos_invoice_items` | `quantity` | sales | Penjualan POS. |
| `pos_return_items` | `quantity` | sales | Retur POS. |
| `promotion_usage_logs` | `qty_used` | sales | Penghitung pemakaian, tetap INT. |

## Urutan migrasi yang disarankan
1. **Penerimaan dan pembelian** (`goods_receipt_items`, `purchase_order_items`,
   `purchase_invoice_items`, `purchase_return_items`, `product_suppliers`,
   `purchase_order_plannings`): migrasi `0034`, ubah purchasing ke
   `BigDecimal`.
2. **Penjualan POS** (`pos_invoice_items`, `pos_return_items`) dan
   `store_product_assortments.display_facing_qty`: migrasi `0035`, ubah sales
   dan catalog; POS mengurangi `inventory_stocks`.
3. **Agregat lama** (`products.stock_quantity`): hapus setelah pembelian dan POS
   pindah ke `inventory_stocks`. Ini tahap terakhir.

## Catatan penerapan
- Ikuti pola `0030`/`0031`: migrasi SQL baru, jangan ubah migrasi lama.
- Domain memakai `BigDecimal`; DTO JSON mengembalikan string.
- Pembulatan half-up pada skala kolom.
- Setelah migrasi modul, hapus entri terkait di `LEGACY_INT_QUANTITIES` pada
  `number_scale_rule_db.rs`.
- Jalankan `cargo fmt`, clippy, build, dan tes terkait sebelum commit.
