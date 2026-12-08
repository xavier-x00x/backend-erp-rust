# PRD — Migrasi Modular Monolith Go ke Rust

## 1. Informasi Dokumen

| Item | Keterangan |
|---|---|
| Nama proyek | Migrasi `go-modular-monolith` ke Rust |
| Versi dokumen | 1.1 |
| Status | Disetujui untuk implementasi |
| Audiens | Junior programmer, AI coding agent, reviewer |
| Terakhir diperbarui | 8 Desember 2026 |

Dokumen ini menjawab **apa yang dibangun dan apa batasannya**. Dokumen ini
tidak menjelaskan cara menulis kode (itu ada di `rules.md`) dan tidak
menjelaskan urutan pengerjaan (itu ada di `MIGRATION_PLAN.md`).

---

## 2. Cara Membaca Dokumentasi

Baca berurutan. Setiap dokumen punya satu tanggung jawab.

| Urutan | Dokumen | Menjawab pertanyaan | Wajib dibaca oleh |
|---|---|---|---|
| 1 | `PRD.md` | Apa yang dibangun? Apa batasannya? | Semua orang |
| 2 | `schema.md` | Bentuk tabel, kolom, tipe data, indeks | Backend, AI agent |
| 3 | `rules.md` | Bagaimana cara menulis kode yang benar | Backend, AI agent |
| 4 | `MIGRATION_PLAN.md` | Dikerjakan mulai dari mana, urutannya apa | Backend, AI agent, PM |

### 2.1 Aturan jika dokumen saling bertentangan

1. `schema.md` adalah acuan untuk **bentuk data** (nama tabel, kolom, tipe).
2. `rules.md` adalah acuan untuk **gaya dan pola kode**.
3. `MIGRATION_PLAN.md` adalah acuan untuk **urutan pengerjaan**.
4. Jika dua dokumen benar-benar bertentangan, **jangan menebak**. Perbaiki
   dokumennya dulu di commit terpisah, baru lanjut menulis kode.

### 2.2 Konvensi penulisan dokumen

- Semua penjelasan memakai Bahasa Indonesia. Istilah teknis (CQRS, repository,
  DTO) dibiarkan dalam bahasa aslinya agar mudah dicari di dokumentasi crate.
- Setiap contoh kode adalah kode **lengkap dan bisa dikompilasi** sejauh
  konteksnya cukup. Potongan yang disederhanakan selalu ditandai `// ...`.
- Blok perintah memakai shell POSIX (Git Bash di Windows).

---

## 3. Ringkasan Proyek

Sistem yang dimigrasi adalah **ERP/POS modular monolith** yang saat ini berjalan
di Go. Migrasi dilakukan ke Rust dengan **fitur, perilaku bisnis, dan struktur
database yang sama**, agar data lama tetap bisa dipakai tanpa konversi besar.

Yang **tidak** berubah:

- Enam modul bisnis: `catalog`, `identity`, `inventory`, `purchasing`,
  `finance`, `sales`.
- Database MySQL di `127.0.0.1:3306`, nama database `noto`.
- Pola CQRS (command untuk tulis, query untuk baca) dan batas antar modul.
- Bentuk API REST di `/api/v1/<modul>/...`.

Yang berubah:

- Bahasa implementasi: Go → Rust.
- Tidak ada garbage collector; kepemilikan memori diperiksa saat compile.
- Error ditangani dengan `Result<T, AppError>`, bukan `error` yang diabaikan.
- Primary key tetap UUID v7, tetapi digenerate di aplikasi (`Uuid::now_v7()`),
  bukan di database.

### 3.1 Alasan migrasi

| Alasan | Penjelasan singkat |
|---|---|
| Performa | Tanpa GC, latensi lebih stabil pada beban tinggi |
| Keamanan tipe | Kesalahan tipe dan `null` tertangkap saat compile |
| Konkurensi | Data race dicegah compiler, bukan dideteksi saat runtime |
| Operasional | Hasil build adalah satu binary tanpa runtime tambahan |

---

## 4. Arsitektur Singkat

Aplikasi adalah **satu binary** yang berisi semua modul (modular monolith).
Modul tidak saling memanggil langsung; komunikasi lewat kontrak data atau
lewat `shared`. Detail struktur folder ada di `rules.md` bagian 1.

### 4.1 Alur satu request

```
HTTP request
   │
   ▼
Middleware (auth JWT → permission)          tower-http + axum middleware
   │
   ▼
Handler HTTP (presentation)                 parse & validasi DTO
   │
   ▼
Command / Query (CQRS)                      logika use case
   │
   ▼
Repository (infrastructure)                 SQL via sqlx
   │
   ▼
MySQL (noto)
```

Aturan penting:

- **Command** mengubah data dan dibungkus transaksi (Unit of Work).
- **Query** hanya membaca; tidak boleh menulis dan tidak memakai transaksi
  kecuali benar-benar perlu konsistensi antar-tabel.
- Handler HTTP **tidak boleh** berisi SQL. SQL hanya ada di `infrastructure/`.

### 4.2 Pembagian tanggung jawab per lapisan

| Lapisan | Isi | Boleh bergantung pada |
|---|---|---|
| `domain` | Entity & aturan bisnis murni | Hanya `std`, `uuid`, `jiff`, `bigdecimal` |
| `ports` | Trait repository & mapper | `domain` |
| `cqrs` | Command/query + handler | `domain`, `ports` |
| `infrastructure` | Implementasi repository, model DB, mapper | `domain`, `ports`, `sqlx` |
| `presentation` | Handler HTTP, DTO, router | `cqrs`, `domain` |

---

## 5. Stack Teknologi

Versi di bawah adalah versi minimum yang dipakai. Jangan menaikkan versi tanpa
memperbarui dokumen ini dan `MIGRATION_PLAN.md` Lampiran B.

| Kebutuhan | Crate / alat | Versi | Alasan dipilih |
|---|---|---|---|
| Web framework | `axum` | 0.8 | Ringan, terintegrasi `tower`, dipakai ekosistem luas |
| Runtime async | `tokio` | 1 | Standar de-facto untuk I/O async |
| Akses database | `sqlx` (fitur `mysql`) | 0.9 | Query async, bind parameter, tanpa ORM berat |
| Waktu (domain) | `jiff` | 1.0 | API waktu modern, pengganti `chrono` |
| Waktu (batas SQL) | `time` | 0.3 | Satu-satunya tipe waktu yang didukung sqlx untuk MySQL |
| Angka uang | `bigdecimal` | 0.4 | Desimal presisi, bukan float |
| UUID | `uuid` (fitur `v7`) | 1 | UUID v7 time-based, sama seperti `uuid.NewV7()` di Go |
| JWT | `jsonwebtoken` | 9 | Encode/decode JWT HS256 |
| Hash password | `bcrypt` | 0.19 | Kompatibel dengan hash lama |
| Middleware HTTP | `tower`, `tower-http` | 0.5, 0.7 | CORS, trace, compression, timeout |
| Validasi input | `validator` | 0.18 | Deklaratif lewat derive |
| Logging | `tracing`, `tracing-subscriber` | 0.1, 0.3 | Log terstruktur + span per request |
| Tracing terdistribusi | `opentelemetry`, `opentelemetry-otlp`, `tracing-opentelemetry` | 0.33 / 0.34 | OTLP ke collector (opsional saat dev) |
| CLI internal | `clap` | 4.5 | Subcommand `serve`, `migrate`, `seed` |
| Cache / session | `redis` | 1.7 | Opsional, hanya jika dibutuhkan |
| HTTP client | `reqwest` | 0.13 | Untuk integrasi pihak ketiga (opsional) |
| Cookie | `cookie` | 0.18 | Sesi berbasis cookie (opsional) |
| Test data | `fake`, `rstest` | 5.1, 0.26 | Generator data & parameterized test |
| Error | `anyhow`, `thiserror` | 1, 2 | `anyhow` untuk boundary, `thiserror` untuk `AppError` |

### 5.1 Catatan versi yang sering salah

- **`jiff-sqlx` belum mendukung MySQL** (hanya PostgreSQL dan SQLite). Karena
  itu tipe waktu di model database memakai `time::PrimitiveDateTime`, lalu
  dikonversi ke `jiff::Timestamp` di mapper. Jangan menambahkan `jiff-sqlx`.
- **sqlx 0.9 membutuhkan Rust 1.94+** dan tidak lagi menerima SQL yang dibentuk
  dengan `format!` (parameter harus `&'static str`). Lihat `rules.md` bagian 7.
- **axum 0.8 memakai `{id}`**, bukan `:id`, untuk path parameter.

---

## 6. Prasyarat Lingkungan

Tidak ada Docker pada proyek ini. Semua layanan berjalan langsung di mesin
developer.

| Prasyarat | Nilai yang dipakai | Cara memeriksa |
|---|---|---|
| Rust toolchain | 1.94 atau lebih baru | `rustc --version` |
| MySQL Server | 8.x, port `3306` | `mysql --version` |
| Database | `noto` (data lama), `noto_test` (test) | `mysql -u root -p -e "SHOW DATABASES;"` |
| User MySQL | `root` / `rootpassword` | `mysql -u root -prootpassword -e "SELECT 1;"` |
| Git Bash (Windows) | versi apa pun | `bash --version` |

> Password di atas mengikuti konfigurasi proyek Go. Bila user MySQL Anda tanpa
> password, ganti `-prootpassword` menjadi `--skip-password` dan tulis
> `DATABASE_URL=mysql://root@127.0.0.1:3306/noto`.

### 6.1 Format koneksi database

Proyek Go memakai DSN gaya driver Go:

```
root:rootpassword@tcp(127.0.0.1:3306)/noto?charset=utf8mb4&parseTime=True&loc=Local
```

`sqlx` memakai URL, bukan DSN gaya Go. Terjemahannya:

```env
DATABASE_URL=mysql://root:rootpassword@127.0.0.1:3306/noto
```

| Parameter Go | Di Rust |
|---|---|
| `tcp(127.0.0.1:3306)` | `@127.0.0.1:3306` pada URL |
| `charset=utf8mb4` | Otomatis; sqlx mengirim `SET NAMES utf8mb4` |
| `parseTime=True` | Tidak perlu; pemetaan waktu diatur fitur `time` sqlx |
| `loc=Local` | Tidak dipakai; aplikasi selalu menyimpan waktu UTC |

### 6.2 Jebakan koneksi MySQL 8

MySQL 8 memakai plugin `caching_sha2_password`. Tanpa TLS, autentikasi ini
butuh fitur `mysql-rsa` pada sqlx. Jika muncul error
`RSA public key is not available`, tambahkan `mysql-rsa` ke fitur sqlx
(sudah disertakan pada Lampiran B `MIGRATION_PLAN.md`).

---

## 7. Fitur per Modul

Legenda kolom **Tabel**: rujukan ke `schema.md`. Tanda `—` berarti tabelnya
belum didefinisikan; daftar celah ada di `schema.md` bagian 9.

### 7.1 Modul `identity`

| Fitur | Tabel |
|---|---|
| Daftar pengguna, detail, ubah, nonaktifkan | `users` |
| Login, logout, refresh sesi | `users`, `user_sessions` |
| Manajemen role | `roles` |
| Manajemen permission | `permissions`, `role_permissions` |

### 7.2 Modul `catalog`

| Fitur | Tabel |
|---|---|
| CRUD produk | `products` |
| Kategori (termasuk sub-kategori) | `categories` |
| Brand | `brands` |
| Satuan (UOM) | `uoms` |
| Pajak | `taxes` |
| Daftar harga & item harga | `price_lists`, `price_list_items` |
| Komposisi produk / BOM | `product_compositions` |

### 7.3 Modul `inventory`

| Fitur | Tabel |
|---|---|
| Toko | `stores` |
| Gudang | `warehouses` |
| Penyesuaian stok | `stock_adjustments` |
| Pembuangan stok | `stock_disposals` |
| Stock opname | `stock_opnames` |
| Batch produksi | `production_batches` |
| Work center | `work_centers` |
| Saldo AP bulanan | `monthly_ap_balances` |
| Transfer stok antar gudang | — |
| Saldo & mutasi stok | — |

### 7.4 Modul `sales`

| Fitur | Tabel |
|---|---|
| Customer | `customers` |
| Register & sesi POS | `pos_registers`, `pos_sessions` |
| Invoice POS & item | `pos_invoices`, `pos_invoice_items` |
| Retur POS & item | `pos_returns`, `pos_return_items` |
| Promo & diskon | `promotions`, `promotions_products` |
| Ringkasan laporan penjualan | `sales_report_summaries` |
| Poin / pengecualian customer | — |

### 7.5 Modul `purchasing`

| Fitur | Tabel |
|---|---|
| Supplier | `suppliers` |
| Produk per supplier | `product_suppliers` |
| Purchase order & item | `purchase_orders`, `purchase_order_items` |
| Purchase invoice & item | `purchase_invoices`, `purchase_invoice_items` |
| Penerimaan barang & item | `goods_receipts`, `goods_receipt_items` |
| Pembayaran invoice | `purchase_invoices` (kolom `paid_amount`, `paid_at`) |
| Laporan aging AP | — (query agregasi) |

### 7.6 Modul `finance`

| Fitur | Tabel |
|---|---|
| Chart of accounts | `chart_of_accounts` |
| Pemetaan akun | `account_mappings` |
| Metode pembayaran | `payment_methods` |
| Jurnal umum & baris jurnal | `journal_entries`, `journal_entry_lines` |
| Snapshot laporan keuangan | `financial_report_snapshots` |
| Expense voucher | — |

---

## 8. Kebutuhan Non-Fungsional

| Kategori | Target | Cara memeriksa |
|---|---|---|
| Performa | Latensi endpoint baca < 50 ms pada data uji 100 ribu baris | Benchmark manual + log durasi query |
| Stabilitas memori | Tidak ada lonjakan akibat GC | Pengamatan RSS saat load test |
| Keandalan | Semua operasi tulis berada dalam transaksi | Code review + test rollback |
| Keamanan | Password di-hash bcrypt; semua route privat butuh JWT | Test 401/403 |
| Observability | Setiap request punya `request_id` dan span | Cek log JSON |
| Portabilitas | Satu binary, tanpa Docker | `cargo build --release` lalu jalankan binary |
| Keterbacaan | `cargo clippy` tanpa warning, `cargo fmt` bersih | CI lokal |

---

## 9. Ruang Lingkup

### 9.1 Termasuk

1. Enam modul bisnis pada bagian 7, lengkap dengan endpoint REST.
2. Skema MySQL yang kompatibel dengan data lama (`schema.md`).
3. Infrastruktur shared: config, database pool, JWT, middleware, UoW,
   validator, logging/telemetry.
4. Migrasi database versi SQL manual di folder `migrations/`.
5. Test unit dan test integrasi memakai MySQL lokal.

### 9.2 Tidak termasuk

1. Frontend / UI apa pun.
2. Docker, `docker-compose`, atau Kubernetes.
3. PostgreSQL.
4. Generate laporan PDF (JasperReport) — akan jadi layanan terpisah.
5. Perubahan aturan bisnis. Migrasi harus **mempertahankan perilaku**, bukan
   memperbaiki desain bisnis.
6. Penulisan ulang data lama (ETL). Data lama dibaca apa adanya.

---

## 10. Definisi Istilah

| Istilah | Arti di proyek ini |
|---|---|
| Modular monolith | Satu aplikasi yang di-deploy sebagai satu binary, tetapi kodenya dipisah per modul dengan batas tegas |
| CQRS | Pemisahan jalur tulis (**command**) dan jalur baca (**query**) |
| Command | Objek + handler yang mengubah state dan mengembalikan ID atau `()` |
| Query | Objek + handler yang hanya membaca dan mengembalikan DTO |
| Aggregate | Kumpulan entity yang diubah bersama dan dijaga konsistensinya |
| Port | Trait yang mendefinisikan kebutuhan domain terhadap dunia luar |
| Repository | Implementasi port untuk mengambil/menyimpan aggregate ke database |
| DTO | Struct khusus untuk bentuk data HTTP (request/response), bukan entity |
| UoW (Unit of Work) | Pembungkus transaksi: `begin`, `commit`, `rollback` |
| Mapper | Fungsi/struct yang mengubah model DB ↔ entity domain ↔ DTO |
| UUID v7 | UUID versi 7: berbasis waktu, terurut, aman untuk primary key |
| DSN | Alamat koneksi database |
| Parity | Perilaku Rust sama dengan perilaku Go untuk input yang sama |

---

## 11. Kriteria Keberhasilan Migrasi

Migrasi dianggap selesai jika seluruh poin berikut terpenuhi:

1. Semua endpoint pada bagian 7 tersedia di `/api/v1/...` dan mengembalikan
   bentuk response yang sama seperti versi Go (field, tipe, status code).
2. Aplikasi dapat membaca database `noto` yang sudah berisi data lama tanpa
   migrasi data manual.
3. `cargo build --release`, `cargo clippy`, dan `cargo fmt --check` bersih.
4. Test unit dan test integrasi hijau terhadap MySQL lokal.
5. Binary berjalan tanpa Docker dan lolos pemeriksaan `/health` serta `/ready`.

---

## 12. Risiko dan Mitigasi

| Risiko | Dampak | Mitigasi |
|---|---|---|
| Perbedaan perilaku due date / timezone | Data tanggal bergeser | Semua waktu disimpan UTC; konversi hanya di presentation |
| `TIMESTAMP` MySQL berhenti di 2038 | Error pada tanggal masa depan | Skema memakai `DATETIME(6)` (lihat `schema.md` bagian 1) |
| Kehilangan presisi uang karena float | Selisih pembukuan | Wajib `bigdecimal::BigDecimal`, dilarang `f64` |
| UUID v7 digenerate di dua tempat | ID tidak konsisten | Hanya aplikasi yang membuat ID; kolom tanpa default |
| Query dinamis memakai `format!` | SQL injection + gagal compile di sqlx 0.9 | Semua nilai lewat bind parameter (`rules.md` bagian 7) |
| Cakupan modul melebar | Migrasi tidak selesai | Ikuti urutan `MIGRATION_PLAN.md`; fitur baru masuk backlog |
