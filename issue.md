# Daftar Gap Paritas Rust vs Go

Urutan pengerjaan: 1 → 2 → 3 → 4 → 6.

## P0 — Perbaiki fondasi data perencanaan

### 1. Lengkapi skema BOM agar sama dengan Go
- Go: `parent_product_id`, `quantity DECIMAL(10,2)`, `scrap_percentage`,
  `uom_id NOT NULL`, `work_center_id`, soft delete.
- Rust lama: `product_id`, `quantity INT`, tanpa `scrap_percentage`, tanpa
  `work_center_id`, tanpa `deleted_at`.
- Dampak: rencana produksi memakai work center pertama, BOM terhapus tetap
  terbaca, batch produksi tidak menghitung susut bahan.
- Langkah: migrasi baru, backfill data, ubah query produksi dan `has_bom`, uji
  BOM dengan scrap.
- Status: selesai (`0025_product_compositions_go_parity.sql`, commit `60d4cfb`).

### 2. Pilih assortment berdasarkan toko dan jalur pasok
- Rencana produksi mengambil satu baris `store_product_assortments` tanpa
  melihat toko atau `supply_source`.
- Rencana transfer memakai gudang tujuan pertama dan DC pertama; nilai
  `source_warehouse_id` assortment hanya override.
- Go mengelompokkan per gudang tujuan dan memakai `source_warehouse_id`.
- Langkah: konteks gudang/toko, filter `supply_source`, dukung lebih dari satu
  gudang tujuan per toko.
- Status: pemilihan assortment produksi selesai (commit `b68b9e8`). Rencana
  transfer baru sebagian.

### 3. Samakan alur approve dengan Go
- Approve rencana transfer harus membuat surat jalan per grup gudang asal dan
  tujuan; approve produksi menggabungkan rencana per gudang dan work center
  menjadi satu batch dengan beberapa output.
- Langkah: buat dokumen dalam satu transaksi, isi `stock_transfer_id` atau
  `production_batch_id`, uji idempotensi.
- Status: selesai (commit `7bc332c`, `accad78`, `97cf43f`).

## P1 — Filter dan perilaku laporan

### 4. Perbaiki filter tanggal dan status yang sudah ada
- Laporan mutasi stok memakai `created_at`; Go memakai tanggal bisnis dan hanya
  status `POSTED`.
- Laporan dead stock memakai status POS `<> 'void'` dan `created_at`; Go memakai
  `PAID`/`COMPLETED` dan `invoice_date`.
- Batas tanggal laporan memakai UTC; Go memakai waktu lokal.
- Dampak: periode dan nilai laporan bisa berbeda dari Go.
- Langkah: tetapkan zona waktu aplikasi, pakai tanggal bisnis atau tambah kolom
  tanggal, filter status yang sama.
- Status: selesai. Migrasi `0027_report_business_dates.sql` menambah
  `disposal_date`, `adjustment_date`, `opname_date`, `invoice_date`, dan kolom
  `status` pada pemusnahan/koreksi. Laporan memakai tanggal itu, status POSTED,
  dan zona waktu lokal. Status invoice POS Rust sekarang `PAID` (dulu `open`),
  jadi filter dead stock sama persis dengan Go: `PAID`/`COMPLETED`. Migrasi
  `0028_pos_invoice_paid_status.sql` mengubah baris lama.

### 5. Tambahkan filter yang bernilai di setiap laporan
- Valuasi stok: `category_id`, `stock_status`, `limit`/`offset`.
- Mutasi stok: `movement_type`, `document_number`, pagination.
- Stok kritis: `category_id`, `supply_source`, validasi threshold harus positif.
- Transfer tidak terpenuhi: `store_id`, `product_id`, `status`, pagination.
- Dead stock: `product_id`, pagination.
- Langkah: satu kontrak filter bersama agar nama dan arti parameter konsisten.
- Status: selesai. Kontrak ada di `crates/inventory/src/domain/report_filter.rs`;
  threshold nol/negatif ditolak dengan 422.

### 6. Samakan filter daftar dokumen
- Daftar rencana produksi dan rencana transfer belum punya `limit`, `offset`,
  `status`, `product_name`, atau filter tanggal. Go sudah memakai pagination dan
  filter `product_name`/`status`.
- Daftar transfer stok belum punya filter gudang, status, atau tanggal.
- Langkah: query filter, metadata pagination, indeks yang sesuai.
- Status: selesai untuk daftar rencana produksi, rencana mutasi DC, dan surat
  jalan. Respons memuat `meta`. Tanpa parameter `limit`, daftar mengembalikan
  semua baris seperti perilaku lama. Indeks filter ada di migrasi
  `0029_report_list_indexes.sql`.

## P2 — Konsistensi dan pengujian

### 7. Tetapkan aturan angka yang sama
- Stok Rust `INT`; Go `DECIMAL(15,3)`.
- BOM Rust `INT`; Go `DECIMAL(10,2)`.
- Rencana produksi Rust mengurangi `reserved_qty`; Go tidak.
- Langkah: putuskan migrasi mengikuti Go atau aturan baru, tulis di dokumen
  paritas.
- Keputusan: `docs/parity.md`. Aturan keras: kuantitas `DECIMAL(15,3)`,
  persentase `DECIMAL(5,2)`, uang `DECIMAL(19,2)`. Migrasi
  `0033_quantity_scale_rule.sql` menyelaraskan kolom decimal yang sudah ada dan
  uji penjaga `number_scale_rule_db` menolak kolom baru yang melanggar. Skala
  Go menjadi rujukan perilaku, bukan skala kolom. Rencana produksi tidak lagi
  mengurangi `reserved_qty`, sedangkan rencana transfer/pembelian tetap
  mengurangi. Query stok rencana produksi sudah diperbaiki dan diuji. Tipe
  domain dan laporan memakai `BigDecimal`; uji pecahan ada di
  `inventory_stock_decimal_db`. Hasil produksi sekarang masuk `inventory_stocks`
  (sumber kebenaran) tanpa pembulatan. Pemakaian bahan BOM juga masuk
  `inventory_stocks`. Kolom agregat `products.stock_quantity` dan port
  `StockRepository` sudah dihapus lewat migrasi `0039`.
  Kuantitas pembelian sudah pindah ke `DECIMAL(15,3)` lewat migrasi `0034`.
  Kuantitas penjualan dan catalog (`pos_invoice_items`, `pos_return_items`,
  `store_product_assortments.display_facing_qty`) pindah lewat migrasi `0035`.
  Kolom `promotion_usage_logs.qty_used` sudah menjadi `DECIMAL(15,3)` lewat
  migrasi `0040`. Tidak ada lagi kolom `INT` kuantitas.

### 8. Audit alur dokumen transfer
- Periksa `ship`, `receive`, `cancel`, `create-return`: transisi status,
  penerimaan sebagian, barang rusak/hilang/lebih, mutasi stok.
- Status: selesai. Hasil audit di `docs/parity.md` bagian 2. Yang diperbaiki:
  `receive` menolak `items` kosong (422) dan respons memuat `return_transfer`.
  Sisanya sudah sama dengan Go; celah `qty_return`/`qty_sent` negatif ada di Go
  juga, jadi tidak diubah.

### 9. Buat matriks uji paritas
- Tabel: fitur, perilaku Go, perilaku Rust, status, bukti uji.
- Isi minimal: perencanaan, approve, laporan, filter tanggal, soft delete.
- Status: selesai. Matriks ada di `docs/parity.md` bagian 3 (23 baris). Satu
  baris masih terbuka: skala stok `DECIMAL(15,3)` menunggu migrasi `0030`.

## P2 Item 10 — Audit kolom kuantitas INT (rencana)
- Dokumen: `docs/decimal-migration-plan.md`.
- Sisa kolom: `stock_adjustments`, `stock_disposals`, `purchase_order_items`,
  `purchase_invoice_items`, `goods_receipt_items`, `purchase_return_items`,
  `pos_invoice_items`, `pos_return_items`, parameter perencanaan, dan
  `products.stock_quantity` (agregat lama).
- Urutan: inventory koreksi/pemusnahan → pembelian/penerimaan → POS →
  parameter → hapus agregat lama.
- Status: selesai. Migrasi `0030`–`0035` mengubah semua kolom kuantitas;
  agregat `products.stock_quantity` dihapus lewat migrasi `0039`; port
  `StockRepository` dihapus.

## P2 Item 11 — Koreksi dan pemusnahan stok decimal
- Migrasi `0032_adjustment_disposal_decimal_scale.sql`.
- Domain, DTO, repository, handler, dan laporan memakai `BigDecimal`.
- Koreksi/pemusnahan sekarang memakai `inventory_stocks`.
- Uji `stock_adjustment_http_db`, `stock_disposal_http_db`, `stock_locking_http_db`,
  `report_filter_http_db` lulus.

## P3 — Tindak lanjut pasca hapus agregat lama

Daftar ini disimpan agar tidak lupa. Kerjakan satu per satu, satu commit per
butir. Butir 8 memakai `DECIMAL(15,3)`, bukan pengecualian `INT`.

1. [x] Segarkan dokumen dan komentar yang masih menyebut `products.stock_quantity`
   sebagai kolom yang ada (`MIGRATION_PLAN.md`, `docs/decimal-migration-plan.md`,
   `docs/parity.md`, `issue.md`, komentar `stock_units.rs` dan
   `update_production_batch_status.rs`).
2. [x] Tambah uji penjaga agar kolom `products.stock_quantity` dan port
   `StockRepository` (`add_stock`/`reduce_stock`) tidak kembali.
3. [x] Cek helper `stock_units::to_stock_units`; hapus bila sudah tidak dipakai.
   Hasil: tidak ada pemanggil; `crates/sales/src/stock_units.rs` dan
   `crates/purchasing/src/stock_units.rs` dihapus.
4. [x] Audit baris lama yang `warehouse_id`-nya `NULL` pada retur pembelian,
   register, dan sesi POS; putuskan backfill atau penanganan khusus.
   Hasil: ketiga kolom sudah `NOT NULL` (migrasi `0037`, `0038`). Di `noto` dan
   `noto_test` tidak ada baris `NULL`. Tidak perlu backfill.
5. [x] Pastikan semua perubahan stok hanya lewat
   `SqlxInventoryStockRepository` di dalam unit of work.
   Hasil: semua tulis `inventory_stocks` di kode sumber ada di
   `crates/inventory/src/infrastructure/repositories/inventory_stock_repository.rs`
   (`update_stock`, `deduct_stock`, `save`), dan semuanya menerima `UnitOfWork`.
   Pemanggil: purchasing (penerimaan, retur), sales (POS invoice/retur/void),
   inventory (koreksi, pemusnahan, opname, transfer, produksi).
6. [x] Tulis rencana rollback untuk migrasi `0039` (penghapusan kolom).
   Hasil: bagian "Rollback migrasi `0039`" di `docs/decimal-migration-plan.md`.
7. [x] Periksa indeks untuk query `SUM(inventory_stocks)` dan
   `update_stock`/`deduct_stock`; ukur satu query nyata sebelum mengubah.
   Hasil: `EXPLAIN` menunjukkan `SUM` rencana pembelian memakai
   `fk_inv_stock_prod`, `DISTINCT product_id` per gudang memakai covering index
   `uq_inv_stock_wh_prod`, dan lookup `warehouse_id + product_id` memakai prefix
   unik yang sama. Tidak perlu indeks baru.
8. [x] Ubah `promotion_usage_logs.qty_used` menjadi `DECIMAL(15,3)`. Domain,
   DTO, repository, dan uji sales memakai `BigDecimal`; hapus entri dari
   `LEGACY_INT_QUANTITIES` dan dari pengecualian `docs/parity.md`.
   Hasil: migrasi `0040_promotion_usage_qty_decimal.sql`; `LEGACY_INT_QUANTITIES`
   sekarang kosong.
9. [x] Migrasi `go-modular-monolith/pkg/go-jasperxml` dan pembuatan PDF PO ke
   Rust, termasuk `templates/PO_Template.jrxml` dan alur notifikasi purchasing.
   Hasil: crate `crates/jasperxml` (parser JRXML, evaluator ekspresi, penulis
   PDF 1.4 mandiri), `JasperPdfGenerator` di modul system, layanan
   `PurchaseOrderNotificationService` di purchasing, migrasi
   `0042_purchase_order_notification.sql`, dan template di
   `templates/PO_Template.jrxml`. Approve PO mengubah status notifikasi menjadi
   `PENDING` lalu memproses email (dengan lampiran PDF) atau WhatsApp menjadi
   `SENT`/`FAILED`. Uji: `crates/jasperxml/tests/po_template.rs`,
   `crates/system/tests/jasper_pdf_generator.rs`, dan
   `crates/purchasing/tests/purchase_order_notification_db.rs`.

## P4 — Multi-cabang multi-gudang

Gap yang ditemukan saat review kesesuaian ERP retail supermarket multi cabang
multi gudang (1 toko bisa lebih dari 1 gudang penyimpanan). Kerjakan satu
per satu, satu commit per butir.

1. `users.store_id` ada di skema (migrasi 0012) tetapi domain `User` dan JWT
   `Claims` tidak membawanya. Cabang user tidak terikat di token; filter
   cabang bergantung input klien.
2. `purchase_orders` tidak punya `warehouse_id` (Go PO punya). Tujuan gudang
   baru dipilih saat penerimaan.
3. `pos_registers`, `pos_sessions`, `pos_invoices`, `pos_returns` tidak
   menyimpan `store_id` langsung (Go menyimpan). Store hanya turunan via
   warehouse.
4. `account_mappings` tidak punya `store_id` (Go mendukung per-cabang dengan
   fallback global).
5. `promotions` tidak punya `store_id` (Go mendukung per-cabang/global).
6. `warehouses.store_id` nullable di DB, tetapi domain `Warehouse::new`
   mewajibkan `store_id`; gudang DC global tidak bisa dibuat lewat domain.

- [x] Void menolak sesi yang sudah ditutup (409), sama seperti retur.
- [x] Void memeriksa keberadaan retur (`has_return`), tidak bergantung pada
  nominal refund.
- [x] Jejak audit void (`voided_by_id`, `void_reason`, `voided_at`) dibaca dan
  tampil di detail invoice; alasan void dibatasi 255 karakter.
- [x] Stok rencana pembelian per toko diambil dengan satu query
  `GROUP BY product_id` per toko, bukan query per produk.
- [x] `schema.md` mencatat kolom audit dari migrasi `0041`.

## Status P4 (multi-cabang multi-gudang)

- [x] Gap 6: `warehouses.store_id` menjadi `Option<Uuid>` di domain, command,
  DTO, repository, mapper.
- [x] Gap 2: `purchase_orders.warehouse_id` (migrasi 0043) ditambahkan di domain,
  command, DTO, repository, mapper, route.
- [x] Gap 5: `promotions.store_id` (migrasi 0044) ditambahkan di domain, DTO,
  command, repository, mapper, route.
- [x] Gap 4: `account_mappings.store_id` (migrasi 0045) ditambahkan di domain,
  DTO, command, repository, mapper, route.
- [x] Gap 1: `users.store_id` ditambahkan di domain, model, mapper, repository;
  JWT membawa `store_id` via `issue_with_store`; `AuthUser.store_id` tersedia;
  create/update user dan register menerima `store_id`.
- [x] Gap 3: kolom `store_id` ditambahkan ke `pos_registers`, `pos_sessions`,
  `pos_invoices`, `pos_returns` (migrasi 0046), field domain/repository/DTO/
  route dihubungkan; store_id diturunkan dari register/session, bukan dari input
  klien.
