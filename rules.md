# Aturan Penulisan Kode (rules.md)

Dokumen ini adalah aturan **wajib**. Jika sebuah contoh kode di dokumen lain
bertentangan dengan aturan di sini, ikuti dokumen ini dan perbaiki contohnya.

## 0. Cara Memakai Dokumen Ini

1. Baca bagian 1–3 sebelum menulis kode pertama.
2. Saat menulis satu fitur, buka bagian 4–12 (pola CQRS, DB, repository, handler).
3. Sebelum commit, jalankan checklist bagian 21.
4. Nomor aturan dipakai sebagai rujukan di review: "melanggar aturan 7.3".

---

## 1. Struktur Workspace

Proyek memakai **Cargo workspace**. Setiap modul adalah crate sendiri, sehingga
batas modul ditegakkan compiler: crate `sales` tidak bisa memakai tipe internal
`catalog` kecuali lewat API publiknya.

```
migrasi/
├── Cargo.toml                 # [workspace] + [workspace.dependencies]
├── Cargo.lock                 # di-commit
├── .env                       # TIDAK di-commit
├── .env.example               # di-commit
├── migrations/
│   ├── 0001_create_tables.sql
│   ├── 0002_add_indexes.sql
│   └── 0003_add_unique_indexes.sql
├── apps/
│   └── api/                   # binary: serve, purge-sessions
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs        # parsing CLI (clap)
│           ├── app.rs         # router + layer
│           └── lib.rs         # re-export AppState + router
└── crates/
    ├── shared/                # config, db, error, jwt, middleware, uow, telemetry
    ├── identity/
    ├── catalog/
    ├── inventory/
    ├── purchasing/
    ├── finance/
    └── sales/
```

`AppState` tinggal di `crates/shared/src/state.rs` agar setiap crate modul bisa
mengekspor `router() -> Router<AppState>` tanpa dependensi siklik ke `apps/api`.

Struktur satu crate modul (contoh `catalog`):

```
crates/catalog/
├── Cargo.toml
└── src/
    ├── lib.rs                 # pub mod ...; pub use router(...)
    ├── domain/
    │   ├── mod.rs
    │   └── product.rs
    ├── ports/
    │   ├── mod.rs
    │   └── product_repository.rs
    ├── cqrs/
    │   ├── mod.rs
    │   ├── commands/
    │   │   ├── mod.rs
    │   │   └── create_product.rs
    │   └── queries/
    │       ├── mod.rs
    │       └── get_product.rs
    ├── infrastructure/
    │   ├── mod.rs
    │   ├── models.rs
    │   ├── mapper.rs
    │   └── repositories/
    │       ├── mod.rs
    │       └── product_repository.rs
    └── presentation/
        ├── mod.rs
        ├── dto.rs
        └── routes.rs
```

### 1.1 Aturan struktur

1. **Tidak ada** folder `cmd/<modul>` seperti di Go. Padanannya `crates/<modul>`.
2. **Tidak boleh** ada dependensi siklik antar crate. Arah yang benar:
   `apps/api` → `crates/<modul>` → `crates/shared`.
3. `crates/shared` **tidak boleh** bergantung pada crate modul mana pun.
4. Nama crate memakai `snake_case` (`catalog`, `purchasing`). Nama folder dan
   nama crate harus sama.
5. Setiap `Cargo.toml` modul memakai versi dari workspace, bukan versi lepas:

```toml
# crates/catalog/Cargo.toml
[package]
name = "catalog"
edition.workspace = true
rust-version.workspace = true

[dependencies]
shared = { path = "../shared" }
axum.workspace = true
serde.workspace = true
sqlx.workspace = true
uuid.workspace = true
jiff.workspace = true
bigdecimal.workspace = true
time.workspace = true
async-trait.workspace = true
thiserror.workspace = true
tracing.workspace = true
```

---

## 2. Batas Modul

1. Modul **tidak memanggil** handler atau repository modul lain secara langsung.
2. Jika modul A butuh data modul B, gunakan salah satu:
   - salinan data yang memang sudah ada di tabel A (denormalisasi yang disengaja), atau
   - trait port yang didefinisikan di modul A dan diimplementasikan pemanggil di
     lapisan `apps/api` (dependency inversion).
3. Tabel milik modul lain **boleh dibaca** lewat query baca khusus, tetapi
   **tidak boleh ditulis**. Penulisan lintas modul hanya lewat command modul
   pemilik data.
4. Setiap modul wajib mengekspor fungsi `pub fn router() -> Router<AppState>`
   agar `apps/api` bisa menggabungkannya.

   Pengecualian: modul yang butuh permission per route (saat ini `identity`)
   mengekspor `pub fn router(state: &AppState) -> Router<AppState>`.
   `from_fn_with_state` menyuntikkan state middleware sendiri, jadi middleware
   `permission` tidak dapat membaca `AppState` milik router; `PermissionGuard`
   perlu `Arc<PermissionChecker>` dari state tersebut.

---

## 3. Lapisan dan Arah Dependensi

| Lapisan | Isi | Boleh bergantung pada | Dilarang |
|---|---|---|---|
| `domain` | Entity, value object, aturan bisnis | `std`, `uuid`, `jiff`, `bigdecimal`, `thiserror` | `sqlx`, `axum`, `serde_json` |
| `ports` | Trait repository & mapper | `domain` | `sqlx`, `axum` |
| `cqrs` | Command/query + handler | `domain`, `ports` | `axum`, `sqlx` langsung |
| `infrastructure` | Repository sqlx, model DB, mapper | `domain`, `ports`, `sqlx`, `time` | `axum` |
| `presentation` | Handler HTTP, DTO, router | `cqrs`, `domain`, `axum` | `sqlx` |

Aturan tambahan:

1. SQL **hanya** boleh ada di `infrastructure/`. Jika sebuah handler berisi
   `sqlx::query`, itu pelanggaran.
2. `domain` tidak boleh memakai `serde` untuk urusan transport. Jika butuh
   serialisasi, lakukan di DTO (`presentation/dto.rs`).
3. `#[derive(sqlx::FromRow)]` hanya untuk struct di `infrastructure/models.rs`.

---

## 4. Pola CQRS

1. **Command** = niat mengubah state. Nama diawali kata kerja:
   `CreateProductCommand`, `AdjustStockCommand`.
2. **Query** = niat membaca. Nama diawali `Get`/`List`/`Find`:
   `GetProductQuery`, `ListProductsQuery`.
3. Setiap command/query punya satu handler. Handler adalah struct terpisah,
   bukan `impl` pada struct command.
4. Command mengembalikan ID atau `()`. Query mengembalikan DTO.
5. Query handler **tidak boleh** memanggil `INSERT`/`UPDATE`/`DELETE`.
6. Command handler **tidak** mengembalikan entity domain ke presentation;
   presentation mengambil ulang lewat query bila perlu response lengkap.

Contoh bentuk yang benar:

```rust
// crates/catalog/src/cqrs/commands/create_product.rs
pub struct CreateProductCommand {
    pub sku: String,
    pub name: String,
    pub category_id: Uuid,
    pub price: BigDecimal,
}

pub struct CreateProductHandler<'a> {
    repo: &'a dyn ProductRepository,
}

impl<'a> CreateProductHandler<'a> {
    pub fn new(repo: &'a dyn ProductRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: CreateProductCommand) -> Result<Uuid, AppError> {
        if cmd.sku.trim().is_empty() {
            return Err(AppError::validation("sku wajib diisi"));
        }
        if self.repo.find_by_sku(&cmd.sku).await?.is_some() {
            return Err(AppError::conflict("sku sudah dipakai"));
        }

        let product = Product::new(cmd.sku, cmd.name, cmd.category_id, cmd.price);
        self.repo.create(&product).await
    }
}
```

> Catatan: handler menerima **trait** (`&dyn ProductRepository`), bukan
> `MySqlPool`. Ini membuat handler bisa diuji tanpa database.

---

## 5. Konvensi Penamaan

| Hal | Aturan | Contoh |
|---|---|---|
| Crate & folder | `snake_case` | `catalog`, `purchasing` |
| Struct, enum, trait | `PascalCase` | `Product`, `AppError` |
| Fungsi, variabel, modul | `snake_case` | `find_by_sku`, `product_id` |
| Konstanta | `SCREAMING_SNAKE_CASE` | `MAX_PAGE_SIZE` |
| File | `snake_case.rs` sesuai tipe utama | `create_product.rs` |
| Tabel & kolom MySQL | `snake_case`, jamak untuk tabel | `purchase_orders`, `created_at` |
| Command/Query | Akhiran `Command` / `Query` | `CreateProductCommand` |
| DTO | Akhiran `Request` / `Response` | `CreateProductRequest` |
| Trait port | Kata benda + `Repository`/`Mapper` | `ProductRepository` |
| Implementasi | Awalan teknologi | `SqlxProductRepository` |

Larangan: nama singkatan yang tidak jelas (`p`, `prd`, `mgr`). Pengecualian
hanya `id`, `sku`, `uom`, `pos`, `ap` karena sudah istilah domain.

---

## 6. Penanganan Error

1. Semua error aplikasi dikonversi ke satu tipe: `AppError` di `crates/shared`.
2. `AppError` memakai `thiserror` dan mengimplementasikan `IntoResponse`.
3. `anyhow` hanya dipakai di `main.rs` dan skrip; **jangan** dipakai di
   signature handler HTTP.
4. Dilarang `unwrap()`, `expect()`, atau `panic!` pada jalur request. Jika
   memang mustahil gagal, tulis komentar alasannya.
5. Pesan error untuk klien tidak boleh memuat detail SQL atau path file.

```rust
// crates/shared/src/error.rs
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    Unauthorized(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Conflict(String),
    #[error("kesalahan internal")]
    Internal(#[source] anyhow::Error),
}

impl AppError {
    pub fn validation(msg: impl Into<String>) -> Self { Self::Validation(msg.into()) }
    pub fn conflict(msg: impl Into<String>) -> Self { Self::Conflict(msg.into()) }
    pub fn not_found(msg: impl Into<String>) -> Self { Self::NotFound(msg.into()) }

    pub fn status(&self) -> StatusCode {
        match self {
            Self::Validation(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            Self::Forbidden(_) => StatusCode::FORBIDDEN,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            Self::Validation(_) => "ERR_VALIDATION",
            Self::Unauthorized(_) => "ERR_UNAUTHORIZED",
            Self::Forbidden(_) => "ERR_FORBIDDEN",
            Self::NotFound(_) => "ERR_NOT_FOUND",
            Self::Conflict(_) => "ERR_CONFLICT",
            Self::Internal(_) => "ERR_INTERNAL",
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        if let Self::Internal(err) = &self {
            tracing::error!(error = ?err, "internal error");
        }
        let body = json!({
            "success": false,
            "data": null,
            "errors": [{ "code": self.code(), "message": self.to_string() }],
            "meta": null
        });
        (self.status(), Json(body)).into_response()
    }
}
```

Konversi otomatis dari error database:

```rust
impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::RowNotFound => Self::not_found("data tidak ditemukan"),
            other => Self::Internal(anyhow::Error::new(other)),
        }
    }
}
```

---

## 7. Akses Database (sqlx 0.9 + MySQL)

### 7.1 Aturan wajib

1. Gunakan `sqlx::MySqlPool`, bukan `PgPool`.
2. **Placeholder MySQL adalah `?`**, bukan `$1`.
3. Semua nilai masuk lewat `.bind(...)`. Dilarang menyisipkan nilai ke string
   SQL dengan `format!`.
4. sqlx 0.9 hanya menerima SQL bertipe `&'static str`. Jika SQL benar-benar
   harus dibentuk saat runtime (mis. nama kolom sorting), batasi pilihannya
   pada `enum` dan bungkus dengan `sqlx::query(sqlx::AssertSqlSafe(sql))`.
5. UUID disimpan sebagai `CHAR(36)`. sqlx memetakan tipe `Uuid` ke `BINARY(16)`
   di MySQL, jadi **selalu bind `id.to_string()`** dan baca sebagai `String`,
   lalu `Uuid::parse_str(...)`.
6. Uang dan kuantitas desimal memakai `bigdecimal::BigDecimal`. Dilarang `f64`.
7. Waktu di model DB memakai `time::PrimitiveDateTime` (kolom `DATETIME(6)`),
   lalu dikonversi ke `jiff::Timestamp` di mapper. Lihat 7.4.
8. Jangan memakai `SELECT *`. Sebut kolom secara eksplisit agar urutan dan
   tipe tidak berubah saat skema berkembang.
9. Query yang dipakai berulang harus punya indeks. Cek `schema.md` bagian 4.

### 7.2 Contoh query yang benar

```rust
// crates/catalog/src/infrastructure/repositories/product_repository.rs
use sqlx::MySqlPool;

pub struct SqlxProductRepository {
    pool: MySqlPool,
}

impl SqlxProductRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl ProductRepository for SqlxProductRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Product>, AppError> {
        let row = sqlx::query_as::<_, ProductRow>(
            "SELECT id, sku, name, category_id, price, is_active, created_at, updated_at \
             FROM products WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }
}
```

### 7.3 Contoh transaksi (satu unit kerja)

```rust
let mut tx = pool.begin().await?;

sqlx::query(
    "UPDATE inventory_stocks SET quantity = quantity + ? \
     WHERE warehouse_id = ? AND product_id = ?",
)
    .bind(qty)
    .bind(warehouse_id.to_string())
    .bind(product_id.to_string())
    .execute(&mut *tx)
    .await?;

tx.commit().await?; // atau tx.rollback().await? saat error
```

### 7.4 Konversi waktu: `time` di DB, `jiff` di domain

`jiff-sqlx` belum mendukung MySQL, jadi konversi dilakukan manual. Simpan satu
helper di `crates/shared/src/time_conv.rs` dan pakai di semua mapper.

```rust
use jiff::Timestamp;
use time::PrimitiveDateTime;

/// DATETIME(6) dari MySQL → Timestamp UTC.
pub fn sql_to_ts(dt: PrimitiveDateTime) -> Result<Timestamp, AppError> {
    Timestamp::from_second(dt.assume_utc().unix_timestamp())
        .map_err(|e| AppError::Internal(anyhow::Error::new(e)))
}

/// Timestamp UTC → DATETIME(6) untuk bind ke MySQL.
pub fn ts_to_sql(ts: Timestamp) -> PrimitiveDateTime {
    let odt = time::OffsetDateTime::from_unix_timestamp(ts.as_second())
        .expect("Timestamp jiff selalu berada dalam rentang OffsetDateTime");
    PrimitiveDateTime::new(odt.date(), odt.time())
}
```

Aturan zona waktu: **database dan domain selalu UTC**. Konversi ke zona lokal
hanya terjadi di presentation, dan hanya jika klien meminta.

### 7.5 Model DB dan mapper

```rust
// infrastructure/models.rs
#[derive(sqlx::FromRow)]
pub struct ProductRow {
    pub id: String,                     // CHAR(36)
    pub sku: String,
    pub name: String,
    pub category_id: String,            // CHAR(36)
    pub price: BigDecimal,              // DECIMAL(19,2)
    pub is_active: bool,                // TINYINT(1)
    pub created_at: PrimitiveDateTime,  // DATETIME(6)
    pub updated_at: PrimitiveDateTime,
}

// infrastructure/mapper.rs
impl TryFrom<ProductRow> for Product {
    type Error = AppError;

    fn try_from(row: ProductRow) -> Result<Self, Self::Error> {
        Ok(Product {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id produk tidak valid")))?,
            sku: row.sku,
            name: row.name,
            category_id: Uuid::parse_str(&row.category_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("category_id tidak valid")))?,
            price: row.price,
            is_active: row.is_active,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}
```

---

## 8. Pola Repository

1. Satu aggregate root = satu trait repository di `ports/`.
2. Trait mendefinisikan kebutuhan domain, bukan kebutuhan SQL. Contoh:
   `find_by_sku` boleh, `select_join_brand` tidak.
3. Repository mengembalikan entity domain atau `Option<entity>`, **tidak pernah**
   mengembalikan `sqlx::Row`.
4. Trait memakai `#[async_trait::async_trait]` dan wajib `Send + Sync`.
5. Operasi tulis mengembalikan `Uuid` (hasil generate) atau `()`.
6. Gunakan `SELECT ... FOR UPDATE` hanya di dalam transaksi, dan jelaskan
   alasannya pada komentar.

```rust
// crates/catalog/src/ports/product_repository.rs
#[async_trait::async_trait]
pub trait ProductRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Product>, AppError>;
    async fn find_by_sku(&self, sku: &str) -> Result<Option<Product>, AppError>;
    async fn create(&self, product: &Product) -> Result<Uuid, AppError>;
    async fn update(&self, product: &Product) -> Result<(), AppError>;
    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError>;
}
```

---

## 9. Unit of Work

Tujuan UoW: satu request tulis = satu transaksi. Jangan meniru pola registry
`map[string]Repository` dari Go — itu tidak idiomatik di Rust dan menyulitkan
compiler.

Aturan:

1. UoW hanya membungkus transaksi: `begin`, `commit`, `rollback`.
2. UoW dimiliki handler selama satu request.
3. Repository menerima `&mut sqlx::MySqlConnection` (dari `&mut *tx`) agar bisa
   ikut transaksi.
4. Jika handler mengembalikan error, transaksi **wajib** di-rollback. Gunakan
   `Drop` atau blok `match` eksplisit.

```rust
// crates/shared/src/uow.rs
pub struct UnitOfWork<'a> {
    tx: sqlx::Transaction<'a, sqlx::MySql>,
}

impl<'a> UnitOfWork<'a> {
    pub async fn begin(pool: &'a MySqlPool) -> Result<Self, AppError> {
        Ok(Self { tx: pool.begin().await? })
    }

    pub fn conn(&mut self) -> &mut sqlx::MySqlConnection {
        &mut self.tx
    }

    pub async fn commit(self) -> Result<(), AppError> {
        self.tx.commit().await?;
        Ok(())
    }

    /// Rollback eksplisit; dipanggil pada jalur error.
    pub async fn rollback(self) -> Result<(), AppError> {
        self.tx.rollback().await?;
        Ok(())
    }
}
```

Pola pemakaian di handler:

```rust
let mut uow = UnitOfWork::begin(&state.pool).await?;
match do_work(&mut uow).await {
    Ok(id) => { uow.commit().await?; Ok(Json(id)) }
    Err(e) => { uow.rollback().await.ok(); Err(e) }
}
```

---

## 10. Middleware HTTP

1. Urutan layer (luar → dalam): `TraceLayer` → `CorsLayer` →
   `CompressionLayer` → `auth` → `permission` → handler.
2. `auth` memvalidasi JWT dari header `Authorization: Bearer <token>` **dan**
   memastikan sesinya masih hidup di `user_sessions` (`revoked_at IS NULL`,
   `expires_at` belum lewat), lalu menyisipkan `AuthUser { user_id, role }` ke
   request extension. Cek sesi inilah yang membuat logout langsung berlaku.
   State-nya dibungkus `shared::middleware::AuthGuard` (config JWT + pool).
3. `permission` membaca `AuthUser` dan mencocokkan requirement route. Jika
   `AuthUser` tidak ada, kembalikan 401 (bukan 403).
4. Middleware tidak boleh mengakses database kecuali benar-benar perlu; cache
   hasil validasi jika sering dipakai. Pengecualian yang disengaja: `auth`
   memeriksa `user_sessions` setiap request (satu lookup unique
   `uq_user_sessions_token_hash`, tanpa cache) agar pencabutan sesi seketika;
   `permission` memakai `PermissionChecker` yang di-cache 60 detik.
5. Semua route publik didaftarkan eksplisit. Route privat didaftarkan pada
   router yang sudah diberi `route_layer`.

```rust
// apps/api/src/app.rs (potongan)
let public = Router::new()
    .route("/health", get(health))
    .route("/api/v1/identity/login", post(identity::presentation::login));

let private = Router::new()
    .merge(catalog::presentation::router())
    .merge(sales::presentation::router())
    .route_layer(axum::middleware::from_fn_with_state(
        shared::middleware::AuthGuard::new(state.config.clone(), state.pool.clone()),
        shared::middleware::auth,
    ));

Router::new().merge(public).merge(private).with_state(state)
```

---

## 11. Handler HTTP dan DTO

1. Handler hanya: ekstrak input → validasi → panggil command/query → bentuk
   response.
2. Path parameter memakai sintaks axum 0.8: `/products/{id}` (**bukan** `:id`).
3. Request DTO memakai `#[derive(Deserialize)]`, response DTO `#[derive(Serialize)]`.
4. DTO tidak boleh sama dengan entity domain.
5. Field uang pada DTO dikirim sebagai **string** agar presisi tidak hilang
   saat di-parse JavaScript. Konversi ke `BigDecimal` di handler.
6. Semua response memakai amplop (envelope) pada bagian 19.

```rust
// presentation/dto.rs
#[derive(Deserialize)]
pub struct CreateProductRequest {
    #[validate(length(min = 1, max = 100))]
    pub sku: String,
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    pub category_id: Uuid,
    /// Dikirim sebagai string, mis. "12500.50"
    pub price: String,
}

#[derive(Serialize)]
pub struct ProductResponse {
    pub id: Uuid,
    pub sku: String,
    pub name: String,
    pub price: String,
    pub is_active: bool,
}
```

```rust
// presentation/routes.rs
pub async fn create_product(
    State(state): State<AppState>,
    Json(req): Json<CreateProductRequest>,
) -> Result<(StatusCode, Json<ApiResponse<ProductResponse>>), AppError> {
    req.validate().map_err(|e| AppError::validation(e.to_string()))?;

    let price: BigDecimal = req.price.parse()
        .map_err(|_| AppError::validation("price bukan angka desimal valid"))?;

    let id = CreateProductHandler::new(state.product_repo.as_ref())
        .handle(CreateProductCommand {
            sku: req.sku,
            name: req.name,
            category_id: req.category_id,
            price,
        })
        .await?;

    let product = GetProductHandler::new(state.product_repo.as_ref())
        .handle(GetProductQuery { id })
        .await?;

    Ok((StatusCode::CREATED, Json(ApiResponse::ok(product))))
}
```

---

## 12. Validasi Input

1. Validasi **bentuk** (wajib diisi, panjang, format) memakai `validator` di DTO.
2. Validasi **aturan bisnis** (SKU unik, stok cukup) ada di command handler,
   bukan di DTO.
3. Pesan validasi berbahasa Indonesia dan menyebut nama field.
4. Jangan memvalidasi ulang hal yang sudah dijamin tipe data (mis. `Uuid` sudah
   pasti UUID).

---

## 13. Testing

1. Test unit tidak menyentuh database. Gunakan implementasi palsu dari trait
   repository (tulis manual atau `mockall`).
2. Test integrasi memakai **MySQL lokal** dengan database `noto_test`.
   Dilarang SQLite dan dilarang testcontainers (proyek ini tanpa Docker).
3. Test yang memakai database harus `#[serial]` (crate `serial_test`) atau
   memakai skema terpisah per test, agar tidak saling menimpa.
4. Setiap command wajib punya test: happy path, validasi gagal, konflik data.
5. Setiap query wajib punya test: data ada, data tidak ada.
6. Nama test menjelaskan perilaku: `create_product_menolak_sku_duplikat`.

```rust
#[tokio::test]
#[serial]
async fn create_product_menolak_sku_duplikat() {
    let pool = test_pool().await;      // helper di tests/common
    reset_tables(&pool).await;
    let repo = SqlxProductRepository::new(pool);

    let handler = CreateProductHandler::new(&repo);
    let cmd = || CreateProductCommand {
        sku: "SKU-001".into(),
        name: "Kopi".into(),
        category_id: Uuid::now_v7(),
        price: BigDecimal::from(10_000),
    };

    handler.handle(cmd()).await.expect("pembuatan pertama harus sukses");
    let err = handler.handle(cmd()).await.expect_err("duplikat harus ditolak");
    assert!(matches!(err, AppError::Conflict(_)));
}
```

Menyiapkan database test:

```bash
mysql -u root -prootpassword -e "CREATE DATABASE IF NOT EXISTS noto_test CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci;"
mysql -u root -prootpassword noto_test < migrations/0001_create_tables.sql
```

---

## 14. Konfigurasi

1. Semua konfigurasi berasal dari environment variable; `.env` hanya untuk
   development dan **tidak di-commit**.
2. `.env.example` wajib memuat semua variabel dengan nilai contoh.
3. Config dibaca sekali saat startup ke struct `Config`; jangan memanggil
   `std::env::var` di tengah request.
4. Variabel wajib yang tidak ada → gagal start dengan pesan jelas, jangan
   memakai nilai default diam-diam untuk `DATABASE_URL` atau `JWT_SECRET`.

```env
# .env.example
APP_PORT=8080
RUST_LOG=info,sqlx=warn
DATABASE_URL=mysql://root:rootpassword@127.0.0.1:3306/noto
JWT_SECRET=ganti-dengan-rahasia-panjang
JWT_EXPIRY_SECONDS=3600
# Opsional
REDIS_URL=redis://127.0.0.1:6379
OTEL_EXPORTER_OTLP_ENDPOINT=http://127.0.0.1:4318/v1/traces
```

---

## 15. Logging dan Telemetry

1. Gunakan `tracing`, bukan `println!`.
2. Setiap request diberi `request_id` (dari header `X-Request-Id` atau
   digenerate) dan dimasukkan ke span.
3. Field log wajib terstruktur: `module`, `operation`, `user_id`, `request_id`.
4. Dilarang mencatat password, token, isi header `Authorization`, atau data
   pribadi lengkap.
5. Level: `error` untuk kegagalan yang perlu perhatian, `warn` untuk anomali
   yang ditangani, `info` untuk kejadian bisnis penting, `debug` untuk
   troubleshooting, `trace` untuk detail query.
6. OpenTelemetry bersifat opsional saat development. Jika endpoint OTLP tidak
   diset, aplikasi tetap jalan hanya dengan log.

---

## 16. Async

1. Semua I/O memakai `async` dan `.await`; dilarang `block_on` di dalam handler.
2. Dilarang menahan lock (`Mutex`/`RwLock`) melewati `.await`. Ambil data,
   lepas lock, baru await.
3. Tugas latar belakang memakai `tokio::spawn` dan harus punya penanganan error
   sendiri (error tidak boleh hilang diam-diam).
4. Operasi yang bisa menggantung wajib dibungkus `tokio::time::timeout`.
5. Jangan membuat koneksi database baru per request; gunakan pool.

---

## 17. Migrasi Database

1. Migrasi adalah file SQL bernomor di `migrations/`, contoh:
   `0001_create_tables.sql`, `0002_add_indexes.sql`.
2. Penamaan ini kompatibel dengan `sqlx::migrate!` bila nanti ingin menjalankan
   migrasi dari aplikasi. Namun alur default proyek ini adalah **menjalankan
   file SQL dengan klien `mysql`**, bukan `sqlx-cli`.
3. File migrasi yang sudah pernah dijalankan **tidak boleh diubah**. Perubahan
   skema = file baru (`0003_add_expense_vouchers.sql`).
4. Setiap file harus idempoten bila memungkinkan: `CREATE TABLE IF NOT EXISTS`,
   `CREATE INDEX` dibungkus pengecekan.
5. Dilarang `DROP TABLE` atau `DROP COLUMN` tanpa persetujuan tertulis di PR.

Cara menjalankan:

```bash
mysql -u root -prootpassword noto < migrations/0001_create_tables.sql
mysql -u root -prootpassword noto < migrations/0002_add_indexes.sql
```

---

## 18. Deployment

1. Build: `cargo build --release`. Hasil: `target/release/api`.
2. Tidak ada Dockerfile dan tidak ada `docker-compose`.
3. Konfigurasi produksi diberikan lewat environment variable (bukan file `.env`
   yang di-commit).
4. Wajib ada endpoint `/health` (proses hidup) dan `/ready` (database bisa
   diakses).
5. Aplikasi harus menangani `SIGINT`/`SIGTERM` dengan graceful shutdown:
   berhenti menerima request baru, tunggu request berjalan, tutup pool.
6. Log produksi berformat JSON, ditulis ke stdout, dirotasi oleh service manager.

---

## 19. Desain API

1. Base path: `/api/v1/<modul>/<resource>`.
2. Resource memakai kata benda jamak: `/products`, `/purchase-orders`.
3. Method: `GET` baca, `POST` buat, `PUT`/`PATCH` ubah, `DELETE` nonaktifkan.
4. Response sukses:

```json
{
  "success": true,
  "data": { "id": "01937b1f-..." },
  "errors": [],
  "meta": null
}
```

5. Response error:

```json
{
  "success": false,
  "data": null,
  "errors": [{ "code": "ERR_VALIDATION", "message": "sku wajib diisi" }],
  "meta": null
}
```

6. Response daftar memakai `meta` untuk paginasi:

```json
{
  "success": true,
  "data": [],
  "errors": [],
  "meta": { "page": 1, "limit": 20, "total": 153, "total_pages": 8 }
}
```

7. Paginasi: query `page` (mulai 1) dan `limit` (default 20, maksimum 100).
8. Sorting: `sort=<kolom>&direction=asc|desc`. Kolom sorting **wajib**
   di-whitelist lewat `enum`, tidak boleh langsung dari string klien.
9. Status code: 200 baca/ubah, 201 buat, 204 hapus, 400 request rusak,
   401 belum login, 403 tidak berhak, 404 tidak ada, 409 konflik,
   422 validasi gagal, 500 kesalahan server.

---

## 20. Keamanan

1. Password di-hash `bcrypt` dengan cost default; dilarang menyimpan plain text
   atau memakai MD5/SHA1.
2. JWT ditandatangani HS256 dengan `JWT_SECRET` minimal 32 karakter.
3. Semua route privat memakai middleware `auth`; route publik didaftarkan
   eksplisit dan di-review.
4. Jangan pernah mengembalikan `password_hash` pada response, termasuk di
   endpoint admin.
5. CORS dibatasi ke origin frontend yang dikenal; `CorsLayer::permissive()`
   hanya boleh di development.
6. Rate limit diterapkan pada `/login` dan endpoint publik lain yang mahal.
7. Semua input yang masuk query memakai bind parameter (aturan 7.1 nomor 3).
8. Token dan password tidak boleh muncul di log (aturan 15 nomor 4).

---

## 21. Gaya Kode Rust

1. `cargo fmt` wajib; CI gagal jika `cargo fmt --check` tidak bersih.
2. `cargo clippy -- -D warnings` wajib bersih.
3. Panjang fungsi maksimum 50 baris; jika lebih, pecah menjadi fungsi bernama.
4. Panjang file maksimum 300 baris; jika lebih, pecah menjadi modul.
5. Semua item `pub` wajib punya doc comment `///` yang menjelaskan **mengapa**,
   bukan mengulang nama fungsi.
6. Gunakan `&str`/`&[T]` pada parameter baca, `String`/`Vec<T>` hanya saat
   mengambil kepemilikan.
7. Prefer `Option`/`Result` daripada sentinel value (`-1`, `""`).
8. Dilarang `unsafe` tanpa diskusi di PR.
9. Import dikelompokkan: `std`, crate eksternal, crate internal.

### 21.1 Checklist sebelum commit

- [ ] `cargo fmt` sudah dijalankan
- [ ] `cargo clippy --all-targets -- -D warnings` bersih
- [ ] `cargo test` hijau (test yang butuh DB memakai `noto_test`)
- [ ] Tidak ada `unwrap()`/`expect()` baru di jalur request
- [ ] Tidak ada SQL di luar `infrastructure/`
- [ ] Tidak ada nilai yang disisipkan ke SQL dengan `format!`
- [ ] File migrasi lama tidak diubah
- [ ] `.env` tidak ikut ter-commit
- [ ] Doc comment ditambahkan untuk item `pub` baru
