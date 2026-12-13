# Dokumen Paritas Rust vs Go

Dokumen ini mencatat keputusan paritas yang disepakati. Sumber kebenaran perilaku
adalah Go (`go-modular-monolith`). Bila Rust menyimpang, penyimpangan harus
tertulis di sini.

## 1. Aturan angka (P2 item 7)

### 1.1 Skala kolom kuantitas persediaan

Rust mengikuti Go. Kolom kuantitas persediaan memakai `DECIMAL(15,3)`.

| Kolom | Go | Rust sekarang | Keputusan |
| --- | --- | --- | --- |
| `inventory_stocks.quantity` | `decimal(15,3)` | `INT` | ubah ke `DECIMAL(15,3)` |
| `inventory_stocks.reserved_qty` | `decimal(15,3)` | `INT` | ubah ke `DECIMAL(15,3)` |
| `product_compositions.quantity` (BOM) | `decimal(10,2)` | `DECIMAL(10,2)` | sudah sama |
| `product_compositions.scrap_percentage` | ada, persen | `DECIMAL(5,2)` | sudah sama |
| `production_batches.quantity_planned` | `decimal(10,2)` | `INT` | ubah ke `DECIMAL(10,2)` |
| `production_batches.quantity_produced` | `decimal(10,2)` | `INT` | ubah ke `DECIMAL(10,2)` |
| `production_batch_outputs.planned_qty` / `actual_qty` | `decimal(10,2)` | `DECIMAL(10,2)` | sudah sama |
| `stock_transfer_items.qty_*` | `decimal(10,2)` | `INT` | ubah ke `DECIMAL(10,2)` |
| `stock_adjustments.quantity`, `stock_disposals.quantity` | kuantitas stok | `INT` | ubah ke `DECIMAL(15,3)` |
| `store_product_assortments` (`safety_stock_qty`, `max_stock_qty`, `reorder_point_qty`) | `decimal(15,3)` | `DECIMAL(15,3)` | sudah sama |

Ringkasan aturan:

- Saldo dan cadangan stok: `DECIMAL(15,3)`. Tiga angka desimal.
- Bahan BOM dan angka rencana/batch: `DECIMAL(10,2)`. Dua angka desimal.
- Uang: `DECIMAL(19,2)`.
- Kuantitas dokumen penjualan dan pembelian (`pos_invoice_items`,
  `purchase_order_items`, dan sejenisnya) tetap `INT` sampai modulnya diaudit.
  Setiap perubahan harus dicatat di tabel ini.

### 1.2 Aritmetika

- Hitung dengan `BigDecimal` di Rust, sama seperti `shopspring/decimal` di Go.
  Jangan pakai `f32` atau `f64` untuk kuantitas dan uang.
- Pembulatan: setengah ke atas (half-up) pada skala kolom saat menyimpan.
  MySQL `DECIMAL` sudah membulatkan half-up. Kode tidak membulatkan lebih awal.
- Perbandingan: pakai nilai `BigDecimal` apa adanya. Jangan pakai selisih
  epsilon. Sesuaikan skala dengan `with_scale` bila perlu.
- Nilai nol dikirim sebagai `0.000`/`0.00` sesuai skala kolom, dan sebagai
  string JSON (bukan angka) agar tidak hilang presisi.

### 1.3 `reserved_qty`

Go mengurangi `reserved_qty` hanya di beberapa tempat. Rust harus sama.

| Konteks | Go | Keputusan Rust |
| --- | --- | --- |
| Stok tersedia rencana produksi | `COALESCE(s.quantity, 0)` — tanpa `reserved_qty` | `SELECT quantity` — sudah sama |
| Rencana transfer | `SUM(quantity - reserved_qty)` | kurangi `reserved_qty` (sudah sama) |
| Rencana pembelian | `quantity - reserved_qty` | kurangi `reserved_qty` |
| Laporan valuasi stok | `available_qty = quantity - reserved_qty` | kurangi `reserved_qty` (sudah sama) |

`reserved_qty` tidak pernah menambah: nilai negatif ditolak, dan
`reserved_qty <= quantity` tidak dipaksakan di basis data.

### 1.4 Langkah implementasi

1. Migrasi `0030` mengubah tipe kolom pada tabel 1.1. Migrasi hanya
   memperlebar tipe; tidak ada baris yang hilang.
2. Ubah tipe domain Rust dari `i32` ke `BigDecimal` untuk kolom yang berubah,
   termasuk DTO respons dan query laporan.
3. ~~Ubah query stok rencana produksi agar memakai `quantity` saja.~~ Selesai:
   `SELECT CAST(quantity AS DECIMAL(15,3))`. Uji:
   `production_plan_stock_ignores_reserved_qty` (stok 7, cadangan 5, hasil 7).
4. Tambah uji stok pecahan (mis. `10.500`) pada rencana produksi, transfer, dan
   laporan setelah migrasi `0030`.

## 2. Audit alur dokumen transfer (P2 item 8)

Sumber pembanding: `stock_transfer_ship.go`, `stock_transfer_receive.go`,
`stock_transfer_cancel.go`, `stock_transfer_create_return.go`, dan
`presentation/http/stock_transfer_handler.go`.

| Alur | Perilaku Go | Perilaku Rust | Status |
| --- | --- | --- | --- |
| `ship` | Hanya `DRAFT`. Isi driver/kendaraan/catatan bila tidak kosong. `items` menimpa `qty_sent`. Tolak stok kurang. Potong stok asal. Status `SHIPPED`. | sama | sama |
| `ship` urutan | Cek stok dan potong per item dalam satu putaran | cek semua dulu, baru potong | beda aman: Rust tidak bisa membuat stok negatif bila ada produk ganda |
| `receive` | Harus `SHIPPED`. `items` wajib, minimal 1. Produk yang tidak dikirim dianggap diterima penuh. Hitung `qty_over`/`qty_lost`. | dulu tidak wajib `items`, sekarang 422 `ERR_VALIDATION` | diperbaiki |
| `receive` selisih | Kelebihan: potong stok asal. Kekurangan: `qty_lost = selisih - rusak`. Barang rusak pada `STANDARD` menjadi SJR otomatis `RETURN_DIRECT_REJECT` berstatus `SHIPPED`. | sama | sama |
| `receive` respons | `{ transfer, return_transfer }` | dulu hanya `transfer`; sekarang `{ transfer, return_transfer }` | diperbaiki |
| `cancel` | Tolak `RECEIVED` dan `CANCELLED`. Bila `SHIPPED`, kembalikan `qty_sent` ke gudang asal. Status `CANCELLED`. | sama | sama |
| `create-return` | Nomor `SJR/yyMM/00001`. Arah toko ke DC. Status `DRAFT`, `parent_transfer_id` diisi. Tanpa `items`, ambil barang rusak. | sama | sama |
| `create-return` `qty_return` | Tidak divalidasi; nilai 0/negatif tetap tersimpan | sama | sama; celah di Go, belum diubah |
| `ship` `qty_sent` negatif | Tidak divalidasi; item dilewati saat potong stok | sama | sama; celah di Go, belum diubah |

Bukti uji: `crates/inventory/tests/stock_transfer_http_db.rs` —
`stock_transfer_receive_auto_return` (respons berisi `transfer` dan
`return_transfer`), `stock_transfer_receive_requires_items` (422), ditambah uji
lama `ship`/`receive`/`cancel`/`create-return`.

## 3. Matriks uji paritas (P2 item 9)

Belum diisi.
