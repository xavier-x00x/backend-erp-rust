# Rencana Migrasi Kuantitas INT ke Decimal

Tanggal audit: 2026-12-13.

## Sudah selesai
- `stock_adjustments.quantity`, `stock_disposals.quantity`: `DECIMAL(15,4)` (`0032`).
- `inventory_stocks.quantity` dan `reserved_qty`: `DECIMAL(15,3)` (`0030`).
- `production_batches.quantity_planned`, `quantity_produced`: `DECIMAL(10,2)` (`0031`).
- `production_batch_outputs.planned_qty`, `actual_qty`: `DECIMAL(10,2)`.
- `stock_transfers` dan `stock_transfer_items` (qty_requested, qty_sent, qty_received, qty_damaged, qty_lost, qty_over): `DECIMAL(10,2)` (`0031`).
- `product_compositions.quantity`: `DECIMAL(10,2)` (`0025`).
- `store_product_assortments.safety_stock_qty`, `reorder_point_qty`, `max_stock_qty`, `display_shelf_capacity`: `DECIMAL(15,3)`.
- Produksi: hasil dan pemakaian bahan masuk `inventory_stocks` (sumber kebenaran).

## Sisa kolom INT yang menyimpan kuantitas
| Tabel | Kolom | Skala Go | Modul Rust | Catatan |
|---|---|---|---|---|
| `products` | `stock_quantity` | tidak ada (agregat lama) | inventory | Tetap INT. Hanya untuk batch lama tanpa gudang. |
| `stock_adjustments` | `quantity` | `DECIMAL(15,4)` | inventory | Selesai (`0032`). |
| `stock_disposals` | `quantity` | `DECIMAL(15,4)` | inventory | Selesai (`0032`). |
| `purchase_order_items` | `quantity` | `DECIMAL(15,3)` | purchasing | Jumlah pesan. |
| `purchase_invoice_items` | `quantity` | `DECIMAL(15,4)` | purchasing | Jumlah ditagih. |
| `goods_receipt_items` | `quantity` | `DECIMAL(15,4)` | purchasing | Jumlah diterima. |
| `purchase_return_items` | `quantity` | `DECIMAL(15,4)` (Go `qty_return`) | purchasing | Jumlah retur. |
| `pos_invoice_items` | `quantity` | `DECIMAL(10,2)` | sales | Penjualan POS. |
| `pos_return_items` | `quantity` | `DECIMAL(15,2)` | sales | Retur POS. |
| `product_suppliers` | `min_order_quantity` | `DECIMAL(15,3)` | purchasing | MOQ. |
| `product_suppliers` | `safety_stock_quantity`, `max_stock_quantity` | INT (Rust) vs Go `DECIMAL` | purchasing | Dari `0011`. |
| `purchase_order_plannings` | `current_stock`, `safety_stock`, `reorder_point`, `recommended_order_qty`, `order_qty` | Go `DECIMAL(15,4)` (sebagian) | purchasing | Perlu cek modul Rust. |
| `store_product_assortments` | `display_facing_qty` | Go `DECIMAL(15,3)` | catalog/store | Kuantitas facing. |
| `promotions` | `qty_used` | INT (Go) | sales | Tetap INT (penghitung penggunaan). |

## Urutan migrasi yang disarankan
1. **Inventory koreksi dan pemusnahan** (`stock_adjustments`, `stock_disposals`): skala `DECIMAL(15,4)`. Alasan: langsung mempengaruhi `inventory_stocks`; risiko stok pecahan. Buat migrasi `0032`, ubah domain/command/DTO/repositori, uji HTTP.
2. **Penerimaan dan pembelian** (`goods_receipt_items`, `purchase_order_items`, `purchase_invoice_items`, `purchase_return_items`): skala `DECIMAL(15,3/4)` sesuai Go. Buat migrasi `0033`-`0034`, ubah purchasing.
3. **Penjualan POS** (`pos_invoice_items`, `pos_return_items`): skala `DECIMAL(10,2)` dan `DECIMAL(15,2)`. Buat migrasi `0035`, ubah sales; POS mengurangi `inventory_stocks`.
4. **Parameter perencanaan** (`product_suppliers`, `purchase_order_plannings`, `store_product_assortments.display_facing_qty`): skala Go. Buat migrasi `0036`.
5. **Agregat lama** (`products.stock_quantity`): hapus atau jadikan view setelah POS dan pembelian pindah ke `inventory_stocks`. Ini tahap terakhir.

## Catatan penerapan
- Ikuti pola `0030`/`0031`: migrasi SQL baru, jangan ubah migrasi lama.
- Domain memakai `BigDecimal`; DTO JSON mengembalikan string.
- Pembulatan half-up pada skala kolom.
- Jalankan `cargo fmt`, clippy, build, dan tes terkait sebelum commit.