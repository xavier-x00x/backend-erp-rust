# Dokumen Paritas Rust vs Go

Dokumen ini mencatat keputusan paritas yang disepakati. Sumber kebenaran perilaku
adalah Go (`go-modular-monolith`). Bila Rust menyimpang, penyimpangan harus
tertulis di sini.

## 1. Aturan angka (P2 item 7)

### 1.0 Aturan keras

Berlaku untuk semua modul, tanpa kecuali selain yang tertulis di 1.1.

| Jenis angka | Tipe kolom | Domain Rust | JSON |
| --- | --- | --- | --- |
| Kuantitas | `DECIMAL(15,3)` | `BigDecimal` | string |
| Persentase | `DECIMAL(5,2)` | `BigDecimal` | string |
| Uang | `DECIMAL(19,2)` | `BigDecimal` | string |

- Tiga angka desimal untuk kuantitas. Dua angka desimal untuk persentase dan
  uang. Jangan memakai `INT`, `FLOAT`, atau `DOUBLE` untuk angka baru.
- Pembulatan half-up ke skala kolom saat menyimpan. Hitung tanpa pembulatan
  awal.
- Uji penjaga: `number_scale_rule_db::schema_follows_hard_number_scale_rule`
  membaca `information_schema` dan gagal bila ada kolom baru yang melanggar.
- Migrasi `0033_quantity_scale_rule.sql` menyelaraskan kolom yang sudah ada.

### 1.1 Skala kolom kuantitas persediaan

Rust memakai skala tetap: kuantitas `DECIMAL(15,3)`, uang `DECIMAL(19,2)`.
Skala Go menjadi rujukan perilaku, bukan skala kolom.

| Kolom | Go | Rust sekarang | Keputusan |
| --- | --- | --- | --- |
| `inventory_stocks.quantity` | `decimal(15,3)` | `DECIMAL(15,3)` | sudah sama (migrasi `0030`) |
| `inventory_stocks.reserved_qty` | `decimal(15,3)` | `DECIMAL(15,3)` | sudah sama (migrasi `0030`) |
| `product_compositions.quantity` (BOM) | `decimal(10,2)` | `DECIMAL(15,3)` | aturan keras (`0033`) |
| `product_compositions.scrap_percentage` | ada, persen | `DECIMAL(5,2)` | sudah sama |
| `production_batches.quantity_planned` | `decimal(10,2)` | `DECIMAL(15,3)` | aturan keras (`0033`) |
| `production_batches.quantity_produced` | `decimal(10,2)` | `DECIMAL(15,3)` | aturan keras (`0033`) |
| `production_batch_outputs.planned_qty` / `actual_qty` | `decimal(10,2)` | `DECIMAL(15,3)` | aturan keras (`0033`) |
| `stock_transfer_items.qty_*` | `decimal(10,2)` | `DECIMAL(15,3)` | aturan keras (`0033`) |
| `stock_adjustments.quantity`, `stock_disposals.quantity` | kuantitas stok | `DECIMAL(15,3)` | aturan keras (`0033`) |
| `store_product_assortments` (`safety_stock_qty`, `max_stock_qty`, `reorder_point_qty`) | `decimal(15,3)` | `DECIMAL(15,3)` | sudah sama |
| `production_plans`, `stock_transfer_plannings` | `decimal(10,2)` | `DECIMAL(15,3)` | aturan keras (`0033`) |

Pengecualian yang disengaja:

- `products.stock_quantity`: agregat lama `INT`, hanya untuk batch tanpa gudang.
  Menunggu penghapusan (tahap terakhir).
- `promotion_usage_logs.qty_used`: penghitung pemakaian promosi, bukan kuantitas
  stok.
- `product_uom_conversions.conversion_rate`: faktor konversi satuan,
  `DECIMAL(19,4)`.
- `products.length`, `width`, `height`, `weight`: dimensi produk,
  `DECIMAL(10,2)`.

Ringkasan aturan:

- Kuantitas: `DECIMAL(15,3)`. Tiga angka desimal.
- Persentase: `DECIMAL(5,2)`. Uang: `DECIMAL(19,2)`.
- Dokumen pembelian sudah memakai `DECIMAL(15,3)` lewat migrasi `0034`. Domain
  purchasing memakai `BigDecimal`; respons JSON kuantitas berupa string tiga
  angka desimal.
- Dokumen penjualan (`pos_invoice_items`, `pos_return_items`) dan
  `store_product_assortments.display_facing_qty` sudah memakai `DECIMAL(15,3)`
  lewat migrasi `0035`. Domain sales memakai `BigDecimal`; respons JSON
  kuantitas berupa string tiga angka desimal.
- Sisa kolom `INT`: `products.stock_quantity` (agregat lama) dan
  `promotion_usage_logs.qty_used` (penghitung pemakaian). Keduanya pengecualian
  tetap; lihat `docs/decimal-migration-plan.md`.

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

1. ~~Migrasi `0030` mengubah tipe kolom pada tabel 1.1.~~ Selesai untuk
   `inventory_stocks` (`0030_stock_decimal_scale.sql`) dan untuk
   `production_batches` serta `stock_transfer_items`
   (`0031_batch_transfer_decimal_scale.sql`). Kolom kuantitas di
   `stock_adjustments`, `stock_disposals`, `goods_receipt_items`, dan dokumen
   jual/beli masih `INT`; modulnya menunggu audit.
2. ~~Ubah tipe domain Rust dari `i32` ke `BigDecimal` untuk kolom yang berubah,~~
   selesai untuk `InventoryStock`, port stok, mutasi transfer, dan laporan
   stok.
3. Uji pecahan:
   `inventory_stock_decimal_db::stock_keeps_three_decimals_through_add_and_deduct`
   (tambah `10.5` + `0.125`, potong `0.125`, saldo `10.5`, kurang saldo 409) dan
   `::stock_rejects_non_positive_deduction` (nol 422).
   `stock_transfer_http_db::stock_transfer_keeps_fractional_quantities` (kirim
   `1.5`, terima `1.25`, hilang `0.25`).
   `production_batch_http_db::production_batch_keeps_fractional_planned_quantity`
   (rencana `2.75` tersimpan utuh).
   `production_batch_bom_http_db::production_batch_completion_keeps_fractional_stock_in_inventory`
   (batch selesai `2.75` menyimpan `2.75` di `inventory_stocks`, agregat lama 0),
   dan pemakaian bahan BOM mengurangi `inventory_stocks`.
4. Sumber kebenaran hasil produksi adalah `inventory_stocks`. Saat batch
   selesai dan batch punya gudang, kuantitas pecahan ditambahkan apa adanya ke
   `inventory_stocks` (skala 2 desimal), dan `actual_qty` tiap output sama dengan
   nilai itu. Pembagian ke output memakai skala 2 desimal; sisa pembulatan masuk
   ke output terakhir.
5. `products.stock_quantity` masih `INT` dan hanya dipakai untuk batch lama yang
   tidak punya gudang, dengan pembulatan half-up. Hasil produksi dan pemakaian
   bahan BOM sekarang masuk `inventory_stocks` (sumber kebenaran) dengan
   `BigDecimal`.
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

## 2.1 Koreksi dan pemusnahan stok

- `stock_adjustments.quantity` dan `stock_disposals.quantity` sekarang
  `DECIMAL(15,4)`; domain dan DTO memakai `BigDecimal`.
- Koreksi positif menambah `inventory_stocks`, negatif mengurangi.
- Pemusnahan mengurangi `inventory_stocks`.
- Laporan pergerakan stok membaca kuantitas sebagai `BigDecimal`.

## 3. Matriks uji paritas (P2 item 9)

Status: `sama` = perilaku Go dan Rust setara; `diperbaiki` = Rust dulu
menyimpang lalu diperbaiki; `beda aman` = sengaja berbeda tetapi tidak merugikan;
`terbuka` = belum sama, masih ada pekerjaan.

| Fitur | Perilaku Go | Perilaku Rust | Status | Bukti uji |
| --- | --- | --- | --- | --- |
| Hitung rencana produksi | Pakai safety stok dinamis (z 1,65), titik pesan ulang, rata-rata jual harian (default 1), simpan rencana bila stok di bawah titik pesan ulang | sama | sama | `production_plan_http_db::production_plan_calculate_and_pending_ok` |
| Stok rencana produksi | `quantity` saja, tanpa `reserved_qty` | dulu `quantity - reserved_qty` | diperbaiki | `production_plan_http_db::production_plan_stock_ignores_reserved_qty` |
| Assortment produksi | Pilih per toko dengan `supply_source = PRODUCTION`, status aktif, belum dihapus | sama | sama | `production_plan_http_db::production_plan_calculate_and_pending_ok` |
| Approve produksi | Satu batch per gudang + work center, beberapa output, satu transaksi | sama | sama | `approve_plan_http_db::approve_production_plan_groups_batch_per_warehouse_and_work_center` |
| Output batch | `quantity_produced` dibagi proporsional, `actual_qty` per output disimpan saat selesai, stok masuk `inventory_stocks` | sama; `actual_qty` = stok di `inventory_stocks` | sama | `production_batch_bom_http_db::production_batch_completion_processes_all_outputs`, `::production_batch_completion_uses_requested_quantity_for_all_outputs`, `::production_batch_completion_keeps_fractional_stock_in_inventory` |
| Konsumsi BOM | `quantity` BOM + `scrap_percentage`, work center dari BOM | sama | sama | `production_batch_bom_http_db::production_batch_consumes_bom` |
| Approve rencana transfer | Satu surat jalan per pasangan gudang asal-tujuan, idempoten (409) | sama | sama | `approve_plan_http_db::approve_stock_transfer_plan_groups_document_per_warehouse_pair` |
| Rencana transfer | `quantity - reserved_qty`, defisit DC, penanda `has_bom` | sama | sama | `stock_transfer_http_db::stock_transfer_planning_calculate_and_pending_ok` (asal/defisit dan `has_bom`; pengurangan `reserved_qty` belum diuji langsung) |
| `ship` transfer | Hanya `DRAFT`, cek stok, potong stok asal, status `SHIPPED` | sama | sama | `stock_transfer_http_db::stock_transfer_create_ship_receive` |
| `receive` transfer | Item wajib minimal 1, hitung `qty_over`/`qty_lost`, SJR otomatis bila ada barang rusak, respons `{ transfer, return_transfer }` | item kosong diterima, respons hanya `transfer` | diperbaiki | `stock_transfer_http_db::stock_transfer_receive_requires_items`, `::stock_transfer_receive_auto_return` |
| `cancel` transfer | Tolak `RECEIVED`/`CANCELLED`, kembalikan stok bila `SHIPPED` | sama | sama | `stock_transfer_http_db::stock_transfer_cancel_restores_stock` |
| `create-return` | Nomor `SJR`, arah toko ke DC, status `DRAFT`, isi otomatis dari barang rusak | sama | sama | `stock_transfer_http_db::stock_transfer_create_return` |
| Laporan mutasi stok | Tanggal bisnis, status `POSTED`, filter tipe dan nomor dokumen | sama | sama | `report_filter_http_db::stock_movement_uses_business_date_status_and_filters` |
| Laporan dead stock | `invoice_date`, status `PAID`/`COMPLETED` | dulu `created_at`, status `<> void` | diperbaiki | `report_filter_http_db::dead_stock_uses_invoice_date_and_paid_status` |
| Filter daftar dokumen | `limit`/`offset`/`status`/`product_name`/tanggal, metadata halaman | Tanpa `limit` mengembalikan semua baris seperti perilaku lama; `limit` dibatasi 200; indeks `0029` | sama | `report_filter_http_db::document_lists_filter_and_paginate`, `::lists_keep_all_rows_without_limit`, `::list_filter_indexes_exist` |
| Filter valuasi stok | `category_id`, `stock_status`, `limit`/`offset` | sama | sama | `report_filter_http_db::stock_valuation_filters_status_and_paginates` |
| Threshold stok kritis | Harus positif | 422 `ERR_VALIDATION` untuk nol/negatif | sama | `report_filter_http_db::low_stock_rejects_non_positive_threshold` |
| Soft delete | Hapus dua kali tetap 204, id asing 404, data terhapus tidak terbaca | sama | sama | `catalog::brand_delete_http_db::hapus_brand_dua_kali_tetap_204_dan_id_asing_404`, `catalog::product_composition_repository_db::repository_product_composition_menyimpan_dan_menghapus` |
| BOM terhapus | Tidak dipakai dalam rencana produksi | sama | sama | `production_plan_http_db::production_plan_calculate_and_pending_ok` (BOM `deleted_at` diabaikan) |
| Pelanggaran FK | 422 `ERR_VALIDATION` | sama | sama | `inventory::update_fk_http_db::put_warehouse_dengan_store_tidak_ada_mengembalikan_422`, `catalog::create_fk_http_db::create_dengan_id_relasi_tidak_ada_mengembalikan_422` |
| Duplikat unik | 409 `ERR_CONFLICT` | sama | sama | `catalog::brand_repository_db::repository_brand_menolak_nama_duplikat`, `inventory::unique_conflict_http_db::kode_duplikat_mengembalikan_409` |
| Stok tidak negatif | Potong stok tidak boleh di bawah nol | sama | sama | `stock_locking_http_db::concurrent_reduction_keeps_stock_non_negative` |
| Skala angka stok dan BOM | Stok `DECIMAL(15,3)`, BOM `DECIMAL(10,2)`, batch dan item transfer `DECIMAL(10,2)` | sama (migrasi `0030`, `0031`) | sama | `inventory_stock_decimal_db::stock_keeps_three_decimals_through_add_and_deduct`, `::stock_rejects_non_positive_deduction`, `stock_transfer_http_db::stock_transfer_keeps_fractional_quantities`, `production_batch_http_db::production_batch_keeps_fractional_planned_quantity` |

Catatan: nama uji `catalog::...` dan `inventory::...` merujuk ke crate pemilik uji.
