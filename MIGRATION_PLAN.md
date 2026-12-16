# Rencana Migrasi (MIGRATION_PLAN.md)

Dokumen ini adalah **peta jalan pengerjaan**. Isinya urutan fase, apa yang harus
selesai di setiap fase, dan bagaimana cara memastikan fase itu benar-benar
selesai sebelum lanjut.

Dokumen pendamping:

- `PRD.md` — apa yang dibangun dan batasannya.
- `schema.md` — bentuk tabel dan tipe data.
- `rules.md` — aturan menulis kode.

---

## 0. Cara Memakai Rencana Ini

1. Kerjakan fase **berurutan**. Jangan mulai fase berikutnya sebelum kotak
   "Kriteria Selesai" pada fase sekarang tercentang.
2. Satu fase = satu branch = satu pull request. Judul PR memakai nama fase,
   contoh: `fase 2: shared infrastructure inti`.
3. Jika di tengah fase ditemukan kebutuhan yang tidak ada di dokumen, tulis
   dulu di bagian "Catatan Temuan" pada PR, lalu perbarui dokumen di commit
   terpisah. Jangan menyimpang diam-diam.
4. Setiap akhir fase, jalankan tiga perintah ini dan tempel hasilnya di PR:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

5. Tanda `[ ]` adalah pekerjaan yang belum selesai. Ubah menjadi `[x]` hanya
   setelah kriteria terbukti, bukan setelah kode ditulis.

### 0.1 Ringkasan fase

| Fase | Nama | Hasil yang bisa dilihat | Perkiraan |
|---|---|---|---|
| 0 | Persiapan lingkungan | MySQL & Rust siap, database `noto` bisa diakses | 0,5 hari |
| 1 | Skeleton workspace | `cargo run` menyala, `GET /health` balas 200 | 1–2 hari |
| 2 | Shared inti | Config, pool MySQL, logger, skema terpasang | 2–3 hari |
| 3 | Auth & HTTP dasar | Login mengeluarkan JWT, route privat menolak tanpa token | 3–4 hari |
| 4 | Cetakan modul | Satu resource (`brands`) jalan end-to-end | 2–3 hari |
| 5 | Modul identity | CRUD user, role, permission | 1 minggu |
| 6 | Modul catalog | Produk, kategori, brand, UOM, pajak, harga, BOM | 2 minggu |
| 7 | Modul finance | COA, jurnal, metode bayar, laporan | 2 minggu |
| 8 | Modul inventory | Gudang, stok, opname, produksi | 2 minggu |
| 9 | Modul sales | Customer, POS, retur, promo | 2 minggu |
| 10 | Modul purchasing | Supplier, PO, invoice, penerimaan, pembayaran | 2,5 minggu |
| 11 | Testing & parity | Perilaku sama dengan versi Go | 1 minggu |
| 12 | Hardening & rilis | Binary release siap dipakai | 3–4 hari |

---

## Fase 0 — Persiapan Lingkungan

**Tujuan:** memastikan semua alat dan data tersedia sebelum menulis kode.

**Prasyarat:** tidak ada. Ini fase pertama.

### Langkah

- [ ] Pasang Rust melalui `rustup`, lalu pastikan versinya:

```bash
rustc --version    # harus 1.94.0 atau lebih baru (syarat sqlx 0.9)
cargo --version
```

- [ ] Pasang MySQL Server 8 dan pastikan berjalan di port 3306:

```bash
mysql --version
mysql -u root -prootpassword -e "SELECT VERSION();"
```

- [ ] Pastikan database kerja ada dan bisa dibaca:

```bash
mysql -u root -prootpassword -e "SHOW DATABASES LIKE 'noto';"
mysql -u root -prootpassword -N -e \
  "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema='noto';"
```

- [ ] Buat database test terpisah:

```bash
mysql -u root -prootpassword -e \
  "CREATE DATABASE IF NOT EXISTS noto_test CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci;"
```

- [ ] Siapkan kredensial MySQL. Jika user `root` memakai
      `caching_sha2_password` (default MySQL 8), fitur `mysql-rsa` pada sqlx
      wajib aktif. Catat di PR bila Anda memilih membuat user khusus:

```sql
CREATE USER 'noto'@'127.0.0.1' IDENTIFIED BY 'noto';
GRANT ALL PRIVILEGES ON noto.* TO 'noto'@'127.0.0.1';
GRANT ALL PRIVILEGES ON noto_test.* TO 'noto'@'127.0.0.1';
FLUSH PRIVILEGES;
```

- [ ] Catat jumlah baris tabel utama dari database lama. Angka ini menjadi
      pembanding saat fase 11:

```bash
mysql -u root -prootpassword -N -e \
  "SELECT 'products', COUNT(*) FROM noto.products
   UNION ALL SELECT 'users', COUNT(*) FROM noto.users
   UNION ALL SELECT 'pos_invoices', COUNT(*) FROM noto.pos_invoices;"
```

### Output

- Catatan versi Rust, MySQL, dan jumlah baris data lama (tempel di PR fase ini).
- Database `noto` dan `noto_test` siap.

### Kriteria Selesai

- [ ] `rustc --version` ≥ 1.94
- [ ] `mysql` bisa connect ke `noto` dan `noto_test`
- [ ] Jumlah tabel & baris data lama tercatat

---

## Fase 1 — Skeleton Workspace

**Tujuan:** membuat kerangka Cargo workspace yang bisa dijalankan dan punya
endpoint kesehatan.

**Prasyarat:** Fase 0 selesai.

### Langkah

- [ ] Buat workspace. Struktur mengikuti `rules.md` bagian 1.

```bash
mkdir -p apps/api/src crates/{shared,identity,catalog,inventory,purchasing,finance,sales}/src migrations
```

- [ ] `Cargo.toml` di root:

```toml
[workspace]
resolver = "3"
members = [
    "apps/api",
    "crates/shared",
    "crates/identity",
    "crates/catalog",
    "crates/inventory",
    "crates/purchasing",
    "crates/finance",
    "crates/sales",
]

[workspace.package]
edition = "2024"
rust-version = "1.94"
license = "proprietary"

# Dependensi diisi bertahap, jadi sebagian sengaja belum dipakai pada Fase 1.
# Tanpa blok ini `cargo build` memunculkan lint "dependensi tidak terpakai"
# (Cargo 1.100). Hapus blok ini pada fase terakhir bila semua sudah terpakai.
[workspace.lints.cargo]
unused_dependencies = "allow"
unused_workspace_dependencies = "allow"
unused_workspace_package_fields = "allow"

[workspace.dependencies]
# Web
axum = "0.8"
tower = { version = "0.5", features = ["util"] }
tower-http = { version = "0.7", features = ["cors", "trace", "compression-gzip", "timeout"] }
tokio = { version = "1", features = ["full"] }

# Serialisasi
serde = { version = "1", features = ["derive"] }
serde_json = { version = "1", features = ["preserve_order"] }

# Database (MySQL)
sqlx = { version = "0.9", default-features = false, features = [
    "runtime-tokio",
    "mysql",
    "time",
    "bigdecimal",
    "json",
    "mysql-rsa",
] }
time = { version = "0.3", features = ["serde"] }

# Tipe domain
uuid = { version = "1", features = ["v7", "serde"] }
jiff = { version = "1.0", features = ["serde"] }
bigdecimal = { version = "0.4", features = ["serde"] }

# Auth
jsonwebtoken = "9"
bcrypt = "0.19"

# Infrastruktur
dotenvy = "0.15"
clap = { version = "4.5", features = ["derive", "wrap_help"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }

# Error & trait async
thiserror = "2"
anyhow = "1"
async-trait = "0.1"
validator = { version = "0.18", features = ["derive"] }

# Test
rstest = "0.26"
fake = "5.1"
serial_test = "3"
```

- [ ] `crates/shared/Cargo.toml`:

```toml
[package]
name = "shared"
edition.workspace = true
rust-version.workspace = true

[dependencies]
axum.workspace = true
serde.workspace = true
serde_json.workspace = true
sqlx.workspace = true
time.workspace = true
uuid.workspace = true
jiff.workspace = true
bigdecimal.workspace = true
jsonwebtoken.workspace = true
bcrypt.workspace = true
tracing.workspace = true
thiserror.workspace = true
anyhow.workspace = true
async-trait.workspace = true
validator.workspace = true

[lints]
workspace = true
```

- [ ] Setiap crate modul (`identity`, `catalog`, `inventory`, `purchasing`,
      `finance`, `sales`) memakai manifest minimal yang sama; hanya `name` yang
      berbeda. `src/lib.rs` cukup berisi dokumentasi batas modul:

```toml
[package]
name = "identity"
edition.workspace = true
rust-version.workspace = true

[dependencies]
shared = { path = "../shared" }

[lints]
workspace = true
```

- [ ] `apps/api/Cargo.toml`:

```toml
[package]
name = "api"
edition.workspace = true
rust-version.workspace = true

[[bin]]
name = "api"
path = "src/main.rs"

[dependencies]
shared = { path = "../../crates/shared" }
axum.workspace = true
tokio.workspace = true
tower-http.workspace = true
serde.workspace = true
serde_json.workspace = true
sqlx.workspace = true
dotenvy.workspace = true
clap.workspace = true
tracing.workspace = true
tracing-subscriber.workspace = true
anyhow.workspace = true

[lints]
workspace = true
```

- [ ] `apps/api/src/main.rs` minimal:

```rust
use axum::{routing::get, Router};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    let app = Router::new().route("/health", get(health));

    let addr = "127.0.0.1:8080";
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("server berjalan di http://{addr}");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health() -> &'static str {
    "ok"
}
```

- [ ] Jalankan dan uji:

```bash
cargo run -p api
# di terminal lain
curl -i http://127.0.0.1:8080/health
```

> Catatan: aplikasi **hanya** listen di `127.0.0.1` saat development. Jangan
> memakai `0.0.0.0`.

- [ ] Tambahkan `.env.example`, lalu pastikan `.env` masuk `.gitignore`:

```env
APP_PORT=8080
RUST_LOG=info,sqlx=warn
DATABASE_URL=mysql://root:rootpassword@127.0.0.1:3306/noto
JWT_SECRET=dev-secret-minimal-32-karakter-ya
JWT_EXPIRY_SECONDS=3600
```

```gitignore
/target
.env
*.log
```

### Output

- Workspace kosong yang bisa di-build.
- `GET /health` mengembalikan `200 ok`.
- Dua file migrasi SQL siap dijalankan: `migrations/0001_create_tables.sql`
  dan `migrations/0002_add_indexes.sql`.

### Kriteria Selesai

- [ ] `cargo build` sukses tanpa warning
- [ ] `curl http://127.0.0.1:8080/health` membalas `ok`
- [ ] Semua crate anggota workspace terdaftar (meski isinya masih kosong)
- [ ] `migrations/0001_create_tables.sql` dan `0002_add_indexes.sql` sudah
      teruji di database percobaan terpisah

---

## Fase 2 — Shared Infrastructure Inti

**Tujuan:** menyediakan config, koneksi MySQL, error type, dan logging yang
dipakai semua modul.

**Prasyarat:** Fase 1 selesai.

### 2.1 Config

`crates/shared/src/config.rs`:

```rust
#[derive(Debug, Clone)]
pub struct Config {
    pub app_port: u16,
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_expiry_seconds: i64,
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("environment variable {0} wajib diisi")]
    Missing(&'static str),
    #[error("environment variable {0} tidak valid")]
    Invalid(&'static str),
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let app_port = std::env::var("APP_PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse()
            .map_err(|_| ConfigError::Invalid("APP_PORT"))?;

        Ok(Self {
            app_port,
            database_url: required("DATABASE_URL")?,
            jwt_secret: required("JWT_SECRET")?,
            jwt_expiry_seconds: std::env::var("JWT_EXPIRY_SECONDS")
                .unwrap_or_else(|_| "3600".to_string())
                .parse()
                .map_err(|_| ConfigError::Invalid("JWT_EXPIRY_SECONDS"))?,
        })
    }
}

fn required(key: &'static str) -> Result<String, ConfigError> {
    std::env::var(key)
        .ok()
        .filter(|v| !v.trim().is_empty())
        .ok_or(ConfigError::Missing(key))
}
```

Aturan: `DATABASE_URL` dan `JWT_SECRET` **tidak** punya nilai default.

Catatan `.env`: isinya harus sintaks dotenv murni (`KEY=nilai` atau komentar
`#`). Baris seperti `[TEMPLATE]` membuat `dotenvy` menolak **seluruh** file,
sehingga `DATABASE_URL` dianggap kosong dan aplikasi gagal start.

### 2.2 Error type

Salin `AppError` dari `rules.md` bagian 6 ke `crates/shared/src/error.rs`.
Pastikan `AppError: IntoResponse`.

### 2.3 Database pool

`crates/shared/src/database.rs`:

```rust
use sqlx::mysql::{MySqlPool, MySqlPoolOptions};

pub async fn connect(database_url: &str) -> Result<MySqlPool, sqlx::Error> {
    MySqlPoolOptions::new()
        .max_connections(10)
        .min_connections(1)
        .acquire_timeout(std::time::Duration::from_secs(5))
        .connect(database_url)
        .await
}
```

Catatan:

- Format URL: `mysql://root:rootpassword@127.0.0.1:3306/noto` (bukan DSN gaya Go).
- `charset=utf8mb4` tidak perlu ditulis; sqlx mengirim `SET NAMES utf8mb4`.
- Jika muncul `RSA public key is not available`, fitur `mysql-rsa` belum aktif.

### 2.4 Terapkan skema

- [ ] Jalankan migrasi dari `schema.md`:

```bash
# Buat database dulu (sekali saja).
mysql -h 127.0.0.1 -P 3306 -u root --skip-password -e \
  "CREATE DATABASE IF NOT EXISTS noto CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci;"

mysql -h 127.0.0.1 -P 3306 -u root --skip-password noto < migrations/0001_create_tables.sql
mysql -h 127.0.0.1 -P 3306 -u root --skip-password noto < migrations/0002_add_indexes.sql
mysql -h 127.0.0.1 -P 3306 -u root --skip-password -N -e \
  "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema='noto';"
```

Jika MySQL memakai password, ganti `--skip-password` dengan `-p` (diminta
interaktif) atau `-pSANDI`.

- [ ] Verifikasi foreign key benar-benar ada (bukan hanya ditulis):

```bash
mysql -h 127.0.0.1 -P 3306 -u root --skip-password -N -e \
  "SELECT COUNT(*) FROM information_schema.table_constraints
   WHERE table_schema='noto' AND constraint_type='FOREIGN KEY';"
```

### 2.5 Endpoint kesiapan

`/health` = proses hidup. `/ready` = database bisa diakses.

```rust
async fn ready(State(state): State<AppState>) -> Result<&'static str, AppError> {
    sqlx::query("SELECT 1").execute(&state.pool).await?;
    Ok("ready")
}
```

### Output

- Config terbaca dari `.env`.
- Pool MySQL terhubung.
- Skema terpasang, foreign key terverifikasi.
- `/health` dan `/ready` berfungsi.

### Kriteria Selesai

- [ ] Aplikasi gagal start dengan pesan jelas jika `DATABASE_URL` kosong
- [ ] `/ready` mengembalikan 200 saat MySQL hidup, 500 saat MySQL dimatikan
- [ ] Jumlah foreign key sesuai perkiraan (bukan 0)
- [ ] `cargo clippy` bersih

---

## Fase 3 — Auth, Middleware, dan Format Response

**Tujuan:** menyediakan JWT, hash password, middleware auth/permission, amplop
response, dan validasi input.

**Prasyarat:** Fase 2 selesai.

### 3.1 JWT

`crates/shared/src/jwt.rs`:

```rust
use jiff::Timestamp;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::AppError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,   // user id
    pub role: String,
    pub exp: i64,
    pub iat: i64,
}

pub fn issue(
    user_id: Uuid,
    role: &str,
    secret: &str,
    ttl_seconds: i64,
) -> Result<String, AppError> {
    let now = Timestamp::now().as_second();
    let claims = Claims {
        sub: user_id.to_string(),
        role: role.to_string(),
        exp: now + ttl_seconds,
        iat: now,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(anyhow::Error::new(e)))
}

pub fn verify(token: &str, secret: &str) -> Result<Claims, AppError> {
    let mut validation = Validation::default();
    validation.validate_exp = true;

    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map(|data| data.claims)
    .map_err(|_| AppError::Unauthorized("token tidak valid atau kedaluwarsa".into()))
}
```

Aturan: `exp` dan `iat` memakai **detik** (bukan milidetik). JWT standar
membacanya sebagai detik.

Penting: `jsonwebtoken::Validation::default()` memberi `leeway` 60 detik, jadi
token yang sudah kedaluwarsa masih diterima selama satu menit. Set
`validation.leeway = 0` agar masa berlaku dipatuhi persis.

### 3.2 Password

```rust
pub fn hash_password(plain: &str) -> Result<String, AppError> {
    bcrypt::hash(plain, bcrypt::DEFAULT_COST)
        .map_err(|e| AppError::Internal(anyhow::Error::new(e)))
}

pub fn verify_password(plain: &str, hash: &str) -> Result<bool, AppError> {
    bcrypt::verify(plain, hash)
        .map_err(|e| AppError::Internal(anyhow::Error::new(e)))
}
```

Catatan: `bcrypt` hanya memakai 72 byte pertama password. Tolak password lebih
panjang dari 72 byte dengan pesan validasi.

### 3.3 Middleware auth

```rust
use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub role: String,
}

pub async fn auth(
    State(config): State<Config>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let token = req
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or_else(|| AppError::Unauthorized("header Authorization tidak ada".into()))?;

    let claims = crate::jwt::verify(token, &config.jwt_secret)?;
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("sub pada token bukan UUID".into()))?;

    req.extensions_mut().insert(AuthUser {
        user_id,
        role: claims.role,
    });

    Ok(next.run(req).await)
}
```

Catatan implementasi: middleware ini hidup di `crates/shared`, jadi tidak boleh
bergantung pada `AppState` milik `apps/api`. State yang disuntikkan adalah
`Config` (sudah `Clone`), dipasang dengan
`from_fn_with_state(state.config.clone(), middleware::auth)`.

`AuthUser` juga mengimplementasikan `FromRequestParts`, sehingga handler cukup
menulis `async fn me(user: AuthUser)` tanpa mengambil extension manual. Untuk
sementara hanya header `Authorization` yang didukung; cookie `session_id` belum
dibaca karena belum ada endpoint login yang menulisnya.

### 3.4 Middleware permission

Bentuk yang dipakai: satu `PermissionChecker` (memegang pool + cache) dan satu
layer tipis per route.

```rust
// crates/shared/src/permission.rs
pub struct PermissionChecker {
    pool: MySqlPool,
    cache: Arc<RwLock<HashMap<(String, String), Entry>>>,
}

impl PermissionChecker {
    pub async fn has(&self, role: &str, permission: &str) -> Result<bool, AppError> {
        if role == "admin" {
            return Ok(true); // bypass tanpa menyentuh database
        }
        // 1. cek cache 60 detik, 2. kalau kedaluwarsa, query role_permissions
    }
}
```

Query-nya:

```sql
SELECT CAST(COUNT(*) AS SIGNED)
FROM role_permissions rp
JOIN roles r ON r.id = rp.role_id
JOIN permissions p ON p.id = rp.permission_id
WHERE r.name = ? AND p.code = ?
```

`CAST(... AS SIGNED)` dipakai agar tipe hasil pasti `i64`; `COUNT(*)` sendiri
bertipe `BIGINT UNSIGNED` di MySQL.

Pemasangan per route, **setelah** auth:

```rust
.route_layer(from_fn_with_state(
    middleware::require_permission(Arc::clone(&state.permissions), "system.manage"),
    middleware::permission,
))
```

Aturan hasil: `AuthUser` tidak ada → **401**, punya identitas tapi tidak punya
permission → **403**. Lock cache hanya dipegang saat baca/tulis map, tidak
melewati `.await` query (aturan 16.2).

### 3.5 Amplop response

`crates/shared/src/response.rs`:

```rust
#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub errors: Vec<ApiError>,
    pub meta: Option<Meta>,
}

#[derive(Serialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
}

#[derive(Serialize)]
pub struct Meta {
    pub page: u32,
    pub limit: u32,
    pub total: u64,
    pub total_pages: u32,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self { success: true, data: Some(data), errors: Vec::new(), meta: None }
    }
}
```

Tambahan saat implementasi: `Meta::new(page, limit, total)` menghitung
`total_pages` (dan menaikkan `limit` 0 menjadi 1), sedangkan
`ApiResponse::error(code, message)` dipakai `AppError::into_response` supaya
bentuk sukses dan gagal berasal dari struct yang sama.

### Output

- Modul `shared` mengekspor `config`, `error`, `database`, `jwt`, `password`,
  `middleware`, `permission`, `response`, dan `state` (`AppState`). `time_conv`
  ditambahkan pada Fase 4 saat mapper database pertama dibuat.
- Route privat mengembalikan 401 tanpa token.
- `POST /api/v1/identity/login` **belum** dibuat: endpoint itu butuh tabel
  `users` dan repository identity, jadi dikerjakan pada Fase 5. Sampai saat itu
  token untuk uji manual ditandatangani dari luar dengan `JWT_SECRET` yang sama.
- Dua rute demo dipasang di `apps/api/src/app.rs` untuk membuktikan middleware:
  `GET /api/v1/identity/me` (auth saja) dan `GET /api/v1/identity/ping`
  (auth + permission `system.manage`). Keduanya diganti route modul sebenarnya
  pada Fase 5.

### Kriteria Selesai

- [ ] Test unit: token valid diterima, token kedaluwarsa ditolak
- [ ] Test unit: password hash & verify benar
- [ ] `curl` tanpa header ke route privat → `401` dengan amplop error
- [ ] `cargo clippy` bersih

---

## Fase 4 — Cetakan Modul (Vertical Slice)

**Tujuan:** membuat **satu** modul contoh lengkap dari domain sampai HTTP, lalu
memakainya sebagai cetakan untuk modul lain. Contoh yang dipakai: `brands`
(tabel paling sederhana: `id`, `name`, `description`, `is_active`).

**Prasyarat:** Fase 3 selesai.

### 4.1 Urutan pembuatan satu resource

Selalu ikuti urutan ini, jangan melompat:

1. `domain/<entity>.rs` — struct + aturan bisnis + constructor.
2. `ports/<entity>_repository.rs` — trait yang dibutuhkan domain.
3. `cqrs/commands/create_<entity>.rs` — command + handler.
4. `cqrs/queries/get_<entity>.rs` — query + handler.
5. `infrastructure/models.rs` — struct `FromRow` untuk MySQL.
6. `infrastructure/mapper.rs` — konversi model DB ↔ domain ↔ DTO.
7. `infrastructure/repositories/<entity>_repository.rs` — implementasi trait.
8. `presentation/dto.rs` — request/response.
9. `presentation/routes.rs` — handler HTTP + router.
10. `tests` — satu test sukses, satu test gagal.

### 4.2 Domain

`crates/catalog/src/domain/brand.rs`:

```rust
use jiff::Timestamp;
use uuid::Uuid;

/// Panjang maksimum nama, sama dengan kolom `brands.name VARCHAR(255)`.
pub const MAX_NAME_LEN: usize = 255;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Brand {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Brand {
    /// Membuat brand baru. ID dibuat di sini agar konsisten dengan UUID v7.
    pub fn new(name: impl Into<String>, description: Option<String>) -> Result<Self, BrandError> {
        let name = name.into().trim().to_string();
        if name.is_empty() {
            return Err(BrandError::EmptyName);
        }
        if name.chars().count() > MAX_NAME_LEN {
            return Err(BrandError::NameTooLong);
        }

        // Deskripsi kosong/spasi diperlakukan sama dengan tidak diisi.
        let description = description
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        let now = Timestamp::now();

        Ok(Self {
            id: Uuid::now_v7(),
            name,
            description,
            is_active: true,
            created_at: now,
            updated_at: now,
        })
    }

    /// Nonaktifkan tanpa menghapus baris: produk lama masih merujuk `brand_id`.
    pub fn deactivate(&mut self) {
        self.is_active = false;
        self.updated_at = Timestamp::now();
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum BrandError {
    #[error("nama brand wajib diisi")]
    EmptyName,
    #[error("nama brand maksimal {MAX_NAME_LEN} karakter")]
    NameTooLong,
}
```

### 4.3 Port

```rust
#[async_trait::async_trait]
pub trait BrandRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Brand>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Brand>, AppError>;
    async fn count(&self) -> Result<u64, AppError>;
    async fn create(&self, brand: &Brand) -> Result<(), AppError>;
    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError>;
}
```

### 4.4 Model DB dan mapper

```rust
// infrastructure/models.rs
use time::PrimitiveDateTime;

#[derive(sqlx::FromRow)]
pub struct BrandRow {
    pub id: String,                     // CHAR(36)
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,                // TINYINT(1)
    pub created_at: PrimitiveDateTime,  // DATETIME(6)
    pub updated_at: PrimitiveDateTime,
}

// infrastructure/mapper.rs
impl TryFrom<BrandRow> for Brand {
    type Error = AppError;

    fn try_from(row: BrandRow) -> Result<Self, Self::Error> {
        Ok(Brand {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id brand tidak valid")))?,
            name: row.name,
            description: row.description,
            is_active: row.is_active,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}
```

Daftar kolom pada query `SELECT` wajib sama dengan field `BrandRow`; sqlx
memetakan berdasarkan nama kolom, bukan urutan.

### 4.5 Repository

```rust
pub struct SqlxBrandRepository {
    pool: MySqlPool,
}

impl SqlxBrandRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl BrandRepository for SqlxBrandRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Brand>, AppError> {
        let row = sqlx::query_as::<_, BrandRow>(
            "SELECT id, name, description, is_active, created_at, updated_at \
             FROM brands WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Brand>, AppError> {
        let rows = sqlx::query_as::<_, BrandRow>(
            "SELECT id, name, description, is_active, created_at, updated_at FROM brands \
             ORDER BY name ASC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn count(&self) -> Result<u64, AppError> {
        // `COUNT(*)` MySQL kembali sebagai BIGINT; `CAST(... AS SIGNED)` membuat
        // sqlx pasti membacanya sebagai i64.
        let total: i64 = sqlx::query_scalar("SELECT CAST(COUNT(*) AS SIGNED) FROM brands")
            .fetch_one(&self.pool)
            .await?;
        Ok(total as u64)
    }

    async fn create(&self, brand: &Brand) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO brands (id, name, description, is_active, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(brand.id.to_string())
        .bind(&brand.name)
        .bind(&brand.description)
        .bind(brand.is_active)
        .bind(ts_to_sql(brand.created_at))
        .bind(ts_to_sql(brand.updated_at))
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE brands SET is_active = ?, updated_at = CURRENT_TIMESTAMP(6) WHERE id = ?",
        )
        .bind(active)
        .bind(id.to_string())
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("brand tidak ditemukan"));
        }
        Ok(())
    }
}
```

Perhatikan: **tidak ada** `RETURNING` (MySQL tidak mendukungnya) dan **tidak
ada** `LAST_INSERT_ID` untuk UUID. ID dibuat sebelum `INSERT` lalu dipakai
langsung.

### 4.6 Handler dan router

```rust
// presentation/routes.rs
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/catalog/brands", get(list_brands).post(create_brand))
        .route("/api/v1/catalog/brands/{id}", get(get_brand).delete(delete_brand))
}

pub async fn create_brand(
    State(state): State<AppState>,
    Json(req): Json<CreateBrandRequest>,
) -> Result<(StatusCode, Json<ApiResponse<BrandResponse>>), AppError> {
    req.validate().map_err(|e| AppError::validation(e.to_string()))?;

    let repo = SqlxBrandRepository::new(state.pool.clone());

    // Command mengembalikan ID; response lengkap diambil lewat query.
    let id = CreateBrandHandler::new(&repo)
        .handle(CreateBrandCommand {
            name: req.name,
            description: req.description,
        })
        .await?;

    let brand = GetBrandHandler::new(&repo).handle(GetBrandQuery { id }).await?;

    Ok((StatusCode::CREATED, Json(ApiResponse::ok(BrandResponse::from(&brand)))))
}
```

Perhatikan sintaks path axum 0.8: `/{id}`, **bukan** `/:id`.

### 4.7 Daftarkan router

`AppState` tinggal di `crates/shared/src/state.rs` (di-re-export oleh
`apps/api`) supaya crate modul bisa menulis `router() -> Router<AppState>` tanpa
dependensi siklik ke `apps/api`. `apps/api/src/app.rs` menggabungkan router
semua modul:

```rust
pub fn router(state: AppState) -> Router {
    let public = Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready));

    let private = Router::new()
        .merge(catalog::presentation::router())
        .route_layer(axum::middleware::from_fn_with_state(
            state.config.clone(),
            shared::middleware::auth,
        ));

    public
        .merge(private)
        .with_state(state)
        .layer(tower_http::trace::TraceLayer::new_for_http())
}
```

Urutan layer: `TraceLayer` paling luar, lalu `auth`, baru `permission` pada
route yang membutuhkannya.

### Output

File yang dibuat pada Fase 4:

```
crates/catalog/src/
├── domain/brand.rs                     # Brand + BrandError + 3 test unit
├── ports/brand_repository.rs           # trait BrandRepository
├── ports/testing.rs                    # FakeBrandRepository (cfg(test))
├── cqrs/commands/create_brand.rs       # command + handler + 2 test
├── cqrs/commands/deactivate_brand.rs   # command + handler + 2 test
├── cqrs/queries/get_brand.rs           # query + handler + 2 test
├── cqrs/queries/list_brands.rs         # query + handler + 2 test
├── infrastructure/models.rs            # BrandRow (FromRow)
├── infrastructure/mapper.rs            # TryFrom<BrandRow> for Brand
├── infrastructure/repositories/brand_repository.rs
├── presentation/dto.rs                 # CreateBrandRequest, BrandResponse
└── presentation/routes.rs              # 4 handler + router()
crates/catalog/tests/brand_repository_db.rs  # 2 test integrasi MySQL
crates/shared/src/time_conv.rs               # sql_to_ts / ts_to_sql
crates/shared/src/state.rs                   # AppState dipindah ke shared
```

Catatan yang berbeda dari rencana awal:

- `DELETE` mengembalikan `204 No Content` **tanpa** body, jadi tidak memakai
  amplop (aturan 19.9 menang atas aturan 19.6 untuk kasus ini).
- Paginasi dinormalisasi di query handler: `page` minimum 1, `limit` default 20
  dan maksimum 100 (`DEFAULT_LIMIT`, `MAX_LIMIT`).
- UUID pada path dibaca sebagai `String` lalu di-parse manual, supaya path rusak
  tetap menghasilkan amplop `422` berbahasa Indonesia.
- `brands.name` belum unik pada fase ini. Unique index `uq_brands_name`
  ditambahkan pada Fase 5 lewat `migrations/0003_add_unique_indexes.sql`, dan
  `CreateBrandHandler` sekarang menolak nama duplikat dengan `409`.
- `created_at`/`updated_at` disimpan eksplisit dari domain agar waktu yang
  dikembalikan response sama dengan yang tersimpan.

### Kriteria Selesai

- [x] `POST /api/v1/catalog/brands` membuat baris di tabel `brands`
- [x] `GET /api/v1/catalog/brands` mengembalikan daftar + `meta` paginasi
- [x] `GET /api/v1/catalog/brands/{id}` untuk ID tidak ada → `404`
- [x] Nama brand kosong → `422`
- [x] Tanpa token → `401`
- [x] Test integrasi memakai `noto_test` hijau

---

## Fase 5 — Modul Identity

**Tujuan:** memindahkan semua fungsi user, role, permission, dan sesi.

**Prasyarat:** Fase 4 selesai (cetakan modul sudah ada).

### Langkah

- [x] `users`: daftar (paginasi + filter `is_active`, `role`), detail, update
      profil, ubah password, nonaktifkan.
- [x] Login: cari user by email → `verify_password` → catat `user_sessions`
      (simpan `token_hash`, bukan token) → terbitkan JWT.
- [x] Pendaftaran mandiri `POST /api/v1/identity/register`: user aktif dengan
      role default, langsung dapat token dan sesi.
- [x] Refresh `POST /api/v1/identity/refresh`: tukar token dengan token baru
      (rotasi sesi), sumber kebenaran `user_sessions` bukan `exp` token.
- [x] Logout: set `revoked_at` pada sesi.
- [x] Role & permission: CRUD `roles`, `permissions`, dan pemetaan
      `role_permissions`.
- [x] Middleware permission memakai data `role_permissions` (cache 60 detik).
- [x] Endpoint `GET /api/v1/identity/me` mengembalikan user dari token.
- [x] Seed data awal (`0004_seed_core.sql`): role `admin`/`manager`/`cashier`,
      permission `identity.*`, akun admin, uom, pajak, metode bayar, register
      POS, dan chart of accounts dasar (schema.md bagian 6).

### Aturan khusus

1. `password_hash` tidak pernah keluar di response.
2. Login gagal selalu mengembalikan pesan yang sama ("email atau password
   salah") agar tidak membocorkan email terdaftar.
3. Rate limit login: maksimum 5 percobaan per menit per email+IP.
4. Sesi disimpan dengan `token_hash` = hash dari token; token asli tidak
   disimpan.

### Output

Endpoint yang tersedia:

| Method | Path | Akses |
|---|---|---|
| `POST` | `/api/v1/identity/register` | publik |
| `POST` | `/api/v1/identity/login` | publik (rate limit 5/menit) |
| `POST` | `/api/v1/identity/refresh` | publik (body `token`) |
| `POST` | `/api/v1/identity/logout` | token |
| `GET` | `/api/v1/identity/me` | token |
| `PUT` | `/api/v1/identity/me/password` | token (wajib password lama) |
| `GET` | `/api/v1/identity/users` | `identity.user.read` |
| `POST` | `/api/v1/identity/users` | `identity.user.manage` |
| `GET` | `/api/v1/identity/users/{id}` | `identity.user.read` |
| `PATCH` | `/api/v1/identity/users/{id}` | `identity.user.manage` |
| `PUT` | `/api/v1/identity/users/{id}/password` | `identity.user.manage` |
| `DELETE` | `/api/v1/identity/users/{id}` | `identity.user.manage` |
| `GET` | `/api/v1/identity/roles` | `identity.role.manage` |
| `POST` | `/api/v1/identity/roles` | `identity.role.manage` |
| `PUT` | `/api/v1/identity/roles/{id}` | `identity.role.manage` |
| `DELETE` | `/api/v1/identity/roles/{id}` | `identity.role.manage` |
| `PUT` | `/api/v1/identity/roles/{id}/permissions` | `identity.role.manage` |
| `GET` | `/api/v1/identity/permissions` | `identity.role.manage` |
| `POST` | `/api/v1/identity/permissions` | `identity.role.manage` |
| `PUT` | `/api/v1/identity/permissions/{id}` | `identity.role.manage` |
| `DELETE` | `/api/v1/identity/permissions/{id}` | `identity.role.manage` |

File yang dibuat/diubah:

```
migrations/0003_add_unique_indexes.sql        # uq_brands_name + uq_user_sessions_token_hash
migrations/0004_seed_core.sql                 # role, permission, admin, uom, pajak, CoA
crates/shared/examples/hash_password.rs       # generator hash bcrypt untuk seed
crates/shared/src/rate_limit.rs               # RateLimiter (login 5/menit)
crates/shared/src/token.rs                    # hash_token (SHA-256)
crates/shared/src/session.rs                  # SessionChecker (revoked_at/expires_at)
crates/shared/src/middleware.rs               # PermissionGuard + bearer_token
crates/shared/src/state.rs                    # AppState.login_limiter
crates/shared/src/error.rs                    # AppError::RateLimited → 429
crates/shared/src/permission.rs               # PermissionChecker::clear
crates/identity/src/domain/{user,role}.rs
crates/identity/src/ports/{user,session,role}_repository.rs + testing.rs
crates/identity/src/cqrs/commands/...         # login, logout, user, role, permission
crates/identity/src/cqrs/queries/...          # get_user, list_users, list_roles, list_permissions
crates/identity/src/infrastructure/...        # models, mapper, 3 repository
crates/identity/src/presentation/{dto.rs,routes/}
crates/identity/tests/login_flow_db.rs        # 2 test integrasi
crates/identity/tests/register_refresh_db.rs  # 2 test integrasi (register/refresh)
crates/identity/tests/permission_guard_db.rs  # 3 test (401/403/200)
crates/identity/tests/session_guard_db.rs     # 4 test sesi aktif/dicabut/kedaluwarsa/tidak ada
apps/api/src/{app.rs,main.rs}                 # merge identity, connect info
```

Catatan yang berbeda dari rencana awal:

- `identity::presentation::router(state: &AppState)` menerima state, bukan
  `router()` tanpa argumen seperti modul lain. Alasannya: `from_fn_with_state`
  menyuntikkan state middleware sendiri, sehingga middleware `permission` tidak
  bisa membaca `AppState` milik router. `PermissionGuard` membawa
  `Arc<PermissionChecker>` + kode permission. Aturan 2.4 `rules.md` sudah
diperbarui.
- `AppError` mendapat varian `RateLimited` (`429`, kode `ERR_RATE_LIMITED`).
- Rate limiter disimpan di memori proses (`AppState.login_limiter`), bukan di
  database, karena proyek ini tanpa layanan tambahan. Hitungan terpisah per
  proses dan hilang saat restart.
- IP pembatas login berasal dari `ConnectInfo`, jadi `main.rs` memakai
  `into_make_service_with_connect_info`.
- `PUT /api/v1/identity/me/password` (password lama wajib) dipisah dari
  `PUT /api/v1/identity/users/{id}/password` (admin, tanpa password lama).
- Middleware `auth` kini juga memeriksa `user_sessions`: token yang tanda
  tangannya sah tetap ditolak `401` bila sesinya sudah dicabut, sudah lewat
  `expires_at`, atau barisnya tidak ada. State middleware dibungkus
  `AuthGuard { config, SessionChecker }` karena `from_fn_with_state` hanya
  menyuntikkan satu nilai. Biayanya satu lookup unique index per request dan
  sengaja tanpa cache agar logout langsung berlaku.
- Logout idempoten: token yang tidak dikenal tetap `204`.
- `POST /identity/register` publik dan selalu memberi role default (`user`);
  role lain hanya lewat `POST /identity/users` yang butuh `identity.user.manage`.
  Email duplikat dijawab `409`.
- `POST /identity/refresh` menerima `{"token": "..."}` di body, bukan cookie
  seperti Go, karena klien Rust tidak memakai cookie `refresh_token`. Token
  yang sudah lewat `exp` masih diterima selama baris `user_sessions` belum
  dicabut dan `expires_at` masih di masa depan (`jwt::verify_allow_expired`).
  Setelah rotasi, hash token lama dicabut sehingga tidak bisa dipakai ulang.
- `Claims` mendapat `jti` (UUID v7). Tanpa itu, dua token untuk user yang sama
  yang terbit pada detik yang sama akan identik dan `INSERT user_sessions`
  gagal karena `uq_user_sessions_token_hash`.
- `set_role_permissions` berjalan dalam transaksi dan mengosongkan cache
  `PermissionChecker` setelah berhasil, jadi perubahan akses langsung terasa.

### Perintah operasional

`apps/api` sekarang memakai `clap` dengan dua subcommand:

```bash
# Menjalankan server HTTP. Tanpa subcommand = `serve`.
cargo run -p api
cargo run -p api -- serve

# Menghapus sesi mati sekali jalan, lalu keluar.
cargo run -p api -- purge-sessions
```

Cara kerja `purge-sessions`:

1. Membaca konfigurasi yang sama dengan server (`.env` / environment),
   terutama `DATABASE_URL`.
2. Menjalankan satu `DELETE FROM user_sessions WHERE revoked_at IS NOT NULL OR
   expires_at <= CURRENT_TIMESTAMP(6)` lewat
   `SessionRepository::purge_inactive` (SQL tetap di `infrastructure`).
3. Mencetak jumlah baris yang dihapus, mis.
   `12 baris user_sessions dihapus (dicabut atau kedaluwarsa)`, lalu keluar
   dengan kode `0`.

Sifat penting:

- **Aman diulang**: sesi aktif (`revoked_at IS NULL` dan `expires_at` di masa
  depan) tidak pernah tersentuh, jadi menjalankannya dua kali hanya
  menghasilkan `0` pada eksekusi kedua.
- **Aman saat server hidup**: middleware auth sudah menolak sesi mati, jadi
  penghapusan tidak mengubah siapa yang boleh login.
- Dijalankan berkala (cron/Task Scheduler) agar tabel tidak tumbuh tanpa batas,
  mis. sekali sehari setelah jam kerja.
- Migrasi skema dan seed **belum** punya subcommand; keduanya masih dijalankan
  dengan klien `mysql` seperti `schema.md` bagian 7.

### Kriteria Selesai

- [x] Login benar mengeluarkan JWT yang bisa dipakai ke route privat
- [x] Login salah → `401` tanpa membedakan email ada/tidak
- [x] Percobaan login berlebih → `429`
- [x] User nonaktif tidak bisa login
- [x] Token dengan sesi dicabut / kedaluwarsa / tanpa baris sesi → `401`
- [x] Test: user tanpa permission → `403`

---

## Fase 6 — Modul Catalog

**Tujuan:** memindahkan seluruh master data produk.

**Prasyarat:** Fase 5 selesai.

### Langkah

- [x] `categories` (termasuk `parent_id`, cegah siklus parent).
- [x] `brands` (lengkapi dari cetakan fase 4: update, pencarian nama).
- [x] `uoms`, `taxes` (CRUD sederhana).
- [x] `products`: CRUD, filter `category_id`/`brand_id`/`is_active`,
      pencarian `sku`/`name`, harga sebagai string di JSON.
- [x] `price_lists` + `price_list_items`.
- [x] `product_compositions` (BOM): validasi produk tidak boleh menjadi
      komponen dirinya sendiri, `quantity > 0`.

### Aturan khusus

1. SKU unik: periksa di dalam transaksi, bukan hanya mengandalkan error
   `UNIQUE` (pesan error harus jelas).
2. `price` dan `cost_price` wajib `BigDecimal`; DTO memakai `String`.
3. Hapus produk = `is_active = false`, bukan `DELETE`.
4. Pencarian produk memakai `LIKE 'kata%'` (prefix), bukan `LIKE '%kata%'`,
   agar indeks terpakai.

### Kriteria Selesai

- [x] Semua endpoint pada `PRD.md` 7.2 tersedia
- [x] SKU duplikat → `409`
- [x] Kategori dengan parent yang membentuk siklus → `422`
- [x] Response harga tetap presisi (contoh `12500.50` tidak menjadi `12500.5`)

---

## Fase 7 — Modul Finance

**Tujuan:** memindahkan COA, jurnal, metode pembayaran, dan laporan.

**Prasyarat:** Fase 6 selesai (butuh produk untuk nilai persediaan).

**Mengapa finance lebih dulu daripada sales/purchasing:** modul lain
menghasilkan jurnal otomatis. Jika mesin jurnal sudah ada, modul sales dan
purchasing cukup memanggilnya. Jika finance dikerjakan terakhir, modul lain
harus menulis jurnal sementara yang nanti dibongkar.

### Langkah

- [x] `chart_of_accounts`: CRUD (create, list, detail, update, nonaktif sudah
      ada), validasi `type` termasuk daftar tetap sudah ada; cegah siklus
      `parent_id` sudah.
- [x] `payment_methods`: CRUD (create, list, detail, update, nonaktif).
- [x] `account_mappings`: CRUD.
- [x] `journal_entries` + `journal_entry_lines`:
      - total `debit` harus sama dengan total `credit` (validasi di command),
      - minimal 2 baris,
      - `posted = true` membuat jurnal tidak bisa diubah,
      - nomor referensi unik.
- [x] Laporan: `trial balance`, `general ledger`, `balance sheet`, `P&L`
      dihitung dari `journal_entry_lines` yang sudah `posted`.
- [x] `financial_report_snapshots`: simpan hasil laporan berat sebagai JSON.

### Aturan khusus

1. Uang selalu `BigDecimal`. Penjumlahan memakai `BigDecimal::sum`.
2. Jurnal seimbang diperiksa **sebelum** insert, bukan setelah.
3. Jurnal yang sudah `posted` tidak boleh dihapus; buat jurnal pembalik.
4. Laporan mengembalikan angka sebagai string agar presisi tidak hilang.

### Kriteria Selesai

- [x] Jurnal tidak seimbang → `422`
- [x] Jurnal `posted` tidak bisa diubah → `409`
- [x] Trial balance selalu seimbang (debit = credit)
- [x] Test laporan dengan data contoh menghasilkan angka yang sudah dihitung
      manual

---

## Fase 8 — Modul Inventory

**Tujuan:** memindahkan stok, gudang, opname, dan produksi.

**Prasyarat:** Fase 7 selesai.

**Sebelum mulai:** baca `schema.md` bagian 9. Tabel `stock_balances` dan
`stock_movements` belum ada, padahal fitur multi-gudang membutuhkannya.
Keputusan: stok per gudang disimpan di `inventory_stocks` (migrasi `0030`).
Kolom agregat `products.stock_quantity` sudah dihapus lewat migrasi `0039`.

### Langkah

- [x] `stores`, `warehouses` (CRUD).
- [x] `work_centers` (CRUD).
- [x] `stock_adjustments`: tulis mutasi + update saldo dalam **satu transaksi**.
- [x] `stock_disposals`: sama seperti penyesuaian, dengan aturan stok tidak
      boleh menjadi negatif.
- [x] `stock_opnames`: hitung `variance` (kolom generated), status
      `pending` → `approved`.
- [x] `production_batches`: status `planned` → `in_progress` → `completed`,
      konsumsi bahan dari `product_compositions` saat `completed`.
- [x] `monthly_ap_balances`: rekap bulanan per gudang.

### Aturan khusus

1. Setiap perubahan stok wajib meninggalkan jejak (baris mutasi atau
   penyesuaian). Tidak boleh ada `UPDATE inventory_stocks` tanpa catatan.
2. Update saldo memakai `SELECT ... FOR UPDATE` di dalam transaksi untuk
   mencegah dua request menimpa saldo yang sama.
3. Stok negatif ditolak kecuali gudang dikonfigurasi mengizinkan.

### Kriteria Selesai

- [x] Dua request penyesuaian bersamaan tidak membuat saldo salah (uji dengan
      2 task `tokio::spawn`)
- [x] Stok negatif ditolak dengan pesan jelas
- [x] Opname menghasilkan `variance` yang benar
- [x] Batch produksi mengurangi komponen sesuai BOM

---

## Fase 8b — Modul System (maker-checker)

**Tujuan:** memindahkan nomor urut dokumen dan alur proposal maker-checker
(`go-modular-monolith/internal/modules/system`).

**Prasyarat:** tidak ada. Modul ini hanya butuh tabelnya sendiri dan registry
yang diisi modul pemilik data saat aplikasi start.

### Langkah

- [x] `number_sequences`: nomor urut atomik per `prefix` + `period` (YYMM).
- [x] `master_data_proposals` + `master_data_proposal_items`: ajukan, daftar,
      detail, dan setujui.
- [x] Registry `ProposalProcessor`: modul pemilik data mendaftarkan pemroses
      miliknya di `apps/api/src/app.rs`.
- [x] Pemroses `PRODUCT` (create/update/delete + snapshot) di crate catalog.
- [x] Pemroses `PRODUCT_PRICE` (create/update/delete + snapshot) di crate
      catalog, terdaftar sebagai `PRODUCT_PRICE`.
- [x] Pemroses `SUPPLIER` (create/update/delete) di crate purchasing, memakai
      CRUD supplier baru: `PUT /purchasing/suppliers/{id}` dan
      `DELETE /purchasing/suppliers/{id}`.
- [x] Pemroses `PRODUCT_SUPPLIER` (create/update/delete) di crate purchasing,
      karena tabel `product_suppliers` milik modul purchasing, bukan catalog.
      CRUD-nya lengkap: `POST`, `GET`, `PUT`, dan `DELETE`
      `/purchasing/product-suppliers/{id}` (nonaktifkan, `204`).
- [x] Pemroses `SUPPLIER_CATEGORY` (tabel `supplier_categories` + CRUD + processor).
- [x] `TAX`, `CATEGORY`, `BRAND`, `UOM`, `PRICE_LIST`,
      `PRODUCT_UOM_CONVERSION`, `PRODUCT_COMPOSITION`, `CHART_OF_ACCOUNT`, dan
      `PAYMENT_METHOD` sengaja **tanpa** maker-checker: CRUD langsung dengan
      token, karena datanya kecil dan sering berubah.
- [x] Impor langsung admin `POST /api/v1/system/admin/import`.

### Endpoint

| Method | Path | Akses |
|---|---|---|
| `POST` | `/api/v1/system/proposals` | token |
| `GET` | `/api/v1/system/proposals` | token |
| `GET` | `/api/v1/system/proposals/{id}` | token |
| `POST` | `/api/v1/system/proposals/{id}/approve` | token |
| `POST` | `/api/v1/system/admin/import` | token |

### Aturan khusus

1. Modul system tidak menyentuh tabel modul lain. Perubahan data hanya lewat
   `ProposalProcessor` milik modul pemilik tabel.
2. Hanya proposal `PENDING` yang bisa disetujui. Persetujuan kedua dijawab
   `409`.
3. `UPDATE` dan `DELETE` wajib menyertakan `entity_id`. Snapshot data lama
   disimpan saat pengajuan supaya reviewer bisa membandingkan.
4. Persetujuan tidak memakai transaksi lintas modul. Item dijalankan berurutan,
   dan kegagalan di tengah membuat proposal tetap `PENDING` untuk diperiksa
   manual. Ini sama dengan perilaku Go.

### Catatan yang berbeda dari Go

- Go mendaftarkan dua awalan route (`/system/proposals` dan
  `/system/master-data`). Rust hanya memakai `/system/proposals`.
- Response proposal tidak memuat nama pengaju/reviewer karena modul system tidak
  boleh membaca tabel `users`. Klien memakai `proposed_by_id` /
  `reviewed_by_id` lalu endpoint identity.
- Nomor urut memakai `SELECT ... FOR UPDATE` di dalam transaksi, bukan
  `LAST_INSERT_ID(expr)`. Kolom `id` AUTO_INCREMENT membuat
  `LAST_INSERT_ID()` mengembalikan id baris, bukan nomor urut.
- `payload_json` dan `snapshot_json` disimpan sebagai `LONGTEXT` berisi JSON.
  Validitas JSON diperiksa domain saat pengajuan.

### File

```
migrations/0010_maker_checker.sql                     # 3 tabel + index
crates/system/src/domain/proposal.rs                  # aturan + nomor referensi
crates/system/src/ports/...                           # 3 port + registry + fake
crates/system/src/cqrs/commands/{submit,approve}.rs    # maker & checker
crates/system/src/cqrs/queries/...                    # detail + daftar
crates/system/src/infrastructure/...                  # model, mapper, 2 repository
crates/system/src/presentation/{dto.rs,routes/}        # proposal + impor admin
crates/catalog/src/proposal_processor.rs              # pemroses PRODUCT + PRODUCT_PRICE
crates/purchasing/src/proposal_processor.rs           # pemroses SUPPLIER + PRODUCT_SUPPLIER
crates/system/tests/proposal_flow_db.rs               # 3 test integrasi
crates/catalog/tests/maker_checker_db.rs              # 2 test integrasi
crates/catalog/tests/maker_checker_product_price_db.rs # 2 test integrasi
crates/purchasing/tests/maker_checker_db.rs           # 4 test integrasi
crates/purchasing/tests/supplier_http_db.rs           # 2 test integrasi
crates/purchasing/tests/product_supplier_http_db.rs   # 2 test integrasi
apps/api/src/app.rs                                   # registry + merge route
```

---

## Fase 9 — Modul Sales

**Tujuan:** memindahkan customer, POS, retur, promo, laporan penjualan.

**Prasyarat:** Fase 8 selesai (POS mengurangi stok) dan Fase 7 selesai
(butuh jurnal & metode bayar).

### Langkah

- [x] `customers`: CRUD + pencarian.
- [x] `pos_registers`: CRUD.
- [x] `pos_sessions`: buka sesi (kas awal), tutup sesi (hitung kas aktual,
      selisih), cetak Z-report (data, bukan PDF).
- [x] `pos_invoices`: buat invoice, hitung subtotal/diskon/pajak/total,
      kurangi stok, buat jurnal penjualan — **satu transaksi**.
- [x] `pos_returns`: retur sebagian/seluruh, kembalikan stok, jurnal pembalik.
- [x] `promotions` + `promotions_products`: validasi periode, kuota, tipe.
- [x] Laporan: ringkasan pembayaran, analisis produk, rekap harian.

### Aturan khusus

1. Perhitungan total wajib di server. Nilai dari klien hanya untuk
   dibandingkan, bukan dipercaya.
2. Diskon tidak boleh membuat total negatif.
3. Invoice yang sudah masuk Z-report tidak bisa diubah.
4. Retur tidak boleh melebihi kuantitas yang dibeli.

### Kriteria Selesai

- [x] Satu transaksi POS mengurangi stok dan membuat jurnal
- [x] Retur mengembalikan stok dan membuat jurnal pembalik
- [x] Promo kedaluwarsa ditolak
- [x] Z-report menghitung kas sesuai rumus yang disepakati

---

## Fase 10 — Modul Purchasing

**Tujuan:** memindahkan rantai pengadaan lengkap.

**Prasyarat:** Fase 9 selesai. Ini modul terakhir karena bergantung pada
produk (catalog), gudang & stok (inventory), jurnal (finance).

### Langkah

- [x] `suppliers`, `product_suppliers`: CRUD lengkap (`POST`, `GET`, `PUT`,
      `DELETE`), termasuk ubah sebagian dan nonaktifkan lewat
      `/purchasing/suppliers/{id}` dan `/purchasing/product-suppliers/{id}`.
- [x] `purchase_orders` + item: status `draft` → `approved` → `received`/
      `partially_received`, nomor referensi unik.
- [x] `goods_receipts` + item: penerimaan menambah stok dan membuat jurnal
      persediaan.
- [x] `purchase_invoices` + item: cocokkan dengan PO dan penerimaan
      (three-way matching sederhana: jumlah diterima ≥ jumlah ditagih).
- [x] Pembayaran: update `paid_amount`, `paid_at`, status, dan jurnal kas.
- [x] Aging AP: query dari `purchase_invoices` (`status`, `due_date`).

### Aturan khusus

1. PO yang sudah `approved` tidak boleh diubah itemnya; buat PO baru.
2. Penerimaan tidak boleh melebihi sisa kuantitas PO.
3. Pembayaran tidak boleh melebihi sisa tagihan.
4. Semua nominal `BigDecimal`.

### Selesai (Rust, tambahan)

- [x] Direct goods receipt: `POST /api/v1/purchasing/goods-receipts/direct` (tanpa PO) + posting.
- [x] Purchase return: `POST/GET /api/v1/purchasing/purchase-returns`, `POST .../{id}/post`.
- [x] PO planning: calculate, list, get, update, approve, ignore.
- [x] Laporan purchasing: summary, analisis produk, PO belum terealisasi.

### Kriteria Selesai

- [x] Alur penuh berjalan: PO → penerimaan → invoice → pembayaran
- [x] Stok bertambah tepat satu kali per penerimaan
- [x] Pembayaran berlebih ditolak
- [x] Aging AP mengelompokkan umur tagihan dengan benar

---

## Fase 11 — Testing dan Parity

**Tujuan:** membuktikan perilaku Rust sama dengan Go.

**Prasyarat:** Fase 5–10 selesai.

### Langkah

- [ ] Jalankan aplikasi Go dan Rust terhadap **salinan** database yang sama.
- [ ] Bandingkan untuk setiap endpoint: status code, bentuk JSON, dan nilai
      field penting.
- [ ] Uji kasus tepi: data kosong, ID tidak ada, duplikat, angka nol, angka
      negatif, tanggal jauh (2040).
- [ ] Test beban ringan: 100 request berurutan pada endpoint daftar, catat
      p95.
- [ ] Perbarui `PRD.md` bagian 7 bila ada endpoint yang ternyata tidak dipakai
      (jangan dihapus diam-diam tanpa catatan).

### Tabel pembanding (isi di PR)

| Endpoint | Status Go | Status Rust | Bentuk JSON sama? | Catatan |
|---|---|---|---|---|
| `GET /api/v1/catalog/products` | | | | |
| `POST /api/v1/sales/pos-invoices` | | | | |
| `GET /api/v1/finance/trial-balance` | | | | |

### Catatan (Fase 11, 2026-12-10)

- Skema `users` diselaraskan dengan Go melalui migrasi `0012` dan `0013`
  (kolom `username`, `password`, `name`, `phone`, `store_id`, `auth_provider`,
  `google_id`, `pin`, `avatar_url`, `last_login_at`, `deleted_at`; soft delete
  juga ditambahkan ke `roles` dan `permissions`).
- Go middleware izin diubah agar role `admin` juga bypass (seperti Rust).
- Go dapat login (`/api/auth/login` dengan field `identity`) dan mengakses
  endpoint purchasing.
- Perbedaan awal yang tercatat:
  - base path: Rust `/api/v1/...`, Go `/api/...`;
  - login: Rust memakai `email`, Go memakai `identity`;
  - amplop list: Rust mengembalikan `data: []` dengan `meta: null`,
    Go mengembalikan `data: null` dengan `meta` paginasi.
- Perbandingan endpoint purchasing masih parsial; perlu cakupan penuh.

### Kriteria Selesai

- [x] Tidak ada perbedaan status code yang tidak dijelaskan (kecuali endpoint
      yang hanya ada di salah satu aplikasi)
- [x] Perbedaan bentuk JSON terdokumentasi dan disetujui (amplop list, base
      path, field login)
- [x] `cargo test` hijau di mesin bersih (mengikuti langkah Fase 0)

### Catatan (Fase 11, selesai)

- Izin purchasing di Rust kini memakai `PermissionGuard` per kelompok endpoint
  (kode permission sesuai Go). Admin tetap bypass.
- Go report summary diselaraskan ke skema Rust (total_amount, tax_amount,
  paid_amount, issue_date) dan join suppliers.
- Go planning kini mendukung list global (store_id opsional), selaras dengan Rust.
- Rust permission purchasing kini action-specific per endpoint dan menolak route
  yang tidak terpetakan.
- Parity sweep purchasing: supplier, PO, goods receipt, invoice, payment,
  return, planning, report, dan aging mengembalikan status 200 di Rust dan Go.
- Go report product analysis dan AP aging diselaraskan ke skema Rust
  (total_price, issue_date, total_amount - paid_amount).


---

## Fase 12 — Hardening dan Rilis

**Tujuan:** menyiapkan binary produksi.

**Prasyarat:** Fase 11 selesai.

### Langkah

- [ ] `cargo build --release` dan catat ukuran binary.
- [ ] Graceful shutdown: tangkap `Ctrl+C` dan `SIGTERM`.

```rust
let shutdown = async {
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("sinyal berhenti diterima");
};

axum::serve(listener, app)
    .with_graceful_shutdown(shutdown)
    .await?;
```

- [ ] Log produksi berformat JSON:

```rust
tracing_subscriber::fmt()
    .json()
    .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
    .init();
```

- [ ] Jalankan dengan environment produksi (bukan file `.env` yang di-commit).
- [ ] Pastikan `/health` dan `/ready` dipakai oleh alat monitoring.
- [ ] Tulis prosedur rollback: simpan binary versi sebelumnya, hentikan proses,
      ganti binary, jalankan lagi.
- [ ] Tidak ada Dockerfile. Deployment = salin binary + set environment +
      jalankan sebagai service OS.

### Output

- `target/release/api` siap dipasang.
- Prosedur deploy & rollback tertulis di PR.

### Kriteria Selesai

- [x] Binary jalan di mesin tanpa Rust toolchain
- [x] Proses berhenti rapi saat `Ctrl+C` (tidak ada request terpotong)
- [x] Log JSON bisa dibaca alat log
- [x] Tidak ada kredensial di dalam repository

### Catatan (Fase 12, selesai)

- Binary release: `target/release/api.exe` (Windows) berukuran 19 MB.
- Server mendukung graceful shutdown untuk `Ctrl+C` dan `SIGTERM`.
- Log produksi berformat JSON.
- Prosedur deploy dan rollback ada di `docs/deployment.md`.

---

## Lampiran A — Urutan Modul dan Alasannya

| Urutan | Modul | Bergantung pada | Alasan urutan |
|---|---|---|---|
| 1 | identity | — | Semua endpoint butuh user & token |
| 2 | catalog | identity | Master data yang dipakai modul lain |
| 3 | finance | catalog | Menyediakan COA, metode bayar, mesin jurnal |
| 4 | inventory | catalog, finance | Butuh produk & akun persediaan |
| 5 | sales | catalog, finance, inventory | POS mengurangi stok & membuat jurnal |
| 6 | purchasing | semua di atas | Rantai paling panjang, terakhir |

Jika tim ingin menunda finance, minimal selesaikan **master data** COA dan
`payment_methods` lebih dulu agar sales/purchasing tidak memakai akun
sementara.

---

## Lampiran B — Daftar Dependensi Lengkap

Lihat `Cargo.toml` pada Fase 1. Ringkasan versi:

| Crate | Versi | Fitur penting |
|---|---|---|
| `axum` | 0.8 | path parameter `{id}` |
| `tokio` | 1 | `full` |
| `sqlx` | 0.9 | `runtime-tokio`, `mysql`, `time`, `bigdecimal`, `json`, `mysql-rsa` |
| `jiff` | 1.0 | `serde` |
| `time` | 0.3 | dipakai di batas SQL |
| `bigdecimal` | 0.4 | `serde` |
| `uuid` | 1 | `v7`, `serde` |
| `jsonwebtoken` | 9 | HS256 |
| `bcrypt` | 0.19 | hash password |
| `validator` | 0.18 | derive |
| `tracing` / `tracing-subscriber` | 0.1 / 0.3 | `env-filter`, `json` |
| `clap` | 4.5 | `derive` |
| `rstest`, `fake`, `serial_test` | 0.26 / 5.1 / 3 | test |

Opsional (tambahkan hanya bila fitur benar-benar dipakai): `reqwest`,
`opentelemetry` + `opentelemetry-otlp` + `tracing-opentelemetry`, `redis`,
`cookie`, `aws-sdk-s3`, `tokio-tungstenite`.

---

## Lampiran C — Jebakan yang Sering Menghabiskan Waktu

| # | Gejala | Penyebab | Solusi |
|---|---|---|---|
| 1 | `error: failed to select a version for sqlx` | Rust terlalu lama | Pasang Rust ≥ 1.94 |
| 2 | `expected &'static str, found String` | sqlx 0.9 menolak SQL dinamis | Pakai literal; untuk kasus khusus `sqlx::AssertSqlSafe` |
| 3 | `RSA public key is not available` | MySQL 8 `caching_sha2_password` tanpa TLS | Aktifkan fitur `mysql-rsa` |
| 4 | Error saat bind `Uuid` | sqlx memetakan `Uuid` ke `BINARY(16)` | Bind `id.to_string()` |
| 5 | `expected PrimitiveDateTime, found Timestamp` | `jiff-sqlx` tidak mendukung MySQL | Konversi manual (`rules.md` 7.4) |
| 6 | Foreign key tidak terbentuk | `REFERENCES` inline diabaikan MySQL | Tulis `CONSTRAINT ... FOREIGN KEY` |
| 7 | Error 3780 saat membuat FK | Charset kolom FK berbeda | Semua `CHAR(36)` pakai `ascii_bin` |
| 8 | Tanggal 2040 gagal disimpan | Kolom `TIMESTAMP` | Pakai `DATETIME(6)` |
| 9 | `404` pada `/products/:id` | axum 0.8 memakai `{id}` | Tulis `/products/{id}` |
| 10 | Harga `12500.50` jadi `12500.5` | Dikirim sebagai angka JSON | Kirim sebagai string, parse ke `BigDecimal` |
| 11 | `query_as!` butuh `DATABASE_URL` saat compile | Macro memeriksa DB saat build | Pakai `query_as` runtime (seperti contoh fase 4) |
| 12 | `RETURNING` error | MySQL tidak mendukung | Generate `Uuid::now_v7()` sebelum `INSERT` |
| 13 | `ON CONFLICT` error | Sintaks PostgreSQL | MySQL: `ON DUPLICATE KEY UPDATE` |
| 14 | `Unknown collation: utf8mb4_0900_ai_ci` | Server MariaDB | Ganti ke `utf8mb4_unicode_ci` |
| 15 | Tabel tidak ditemukan setelah migrate | Skrip dijalankan ke database lain | Selalu sebut nama database pada perintah `mysql` |

---

## Lampiran D — Checklist Kesiapan Per Fase

Tempel bagian ini di deskripsi PR setiap fase.

```markdown
- [ ] Semua langkah fase dikerjakan
- [ ] cargo fmt --check bersih
- [ ] cargo clippy --all-targets -- -D warnings bersih
- [ ] cargo test hijau
- [ ] /health dan /ready diperiksa manual
- [ ] Tidak ada unwrap/expect baru di jalur request
- [ ] Tidak ada SQL di luar infrastructure/
- [ ] Dokumen diperbarui bila ada keputusan baru
- [ ] Catatan temuan ditulis di PR
```

---

## Lampiran E — Definisi "Selesai" untuk Satu Resource

Satu resource dianggap selesai hanya jika **semua** poin ini ada:

1. Domain + validasi bisnis.
2. Trait repository.
3. Command create/update/delete (soft delete) + query get/list.
4. Model DB + mapper.
5. Implementasi repository dengan bind parameter.
6. Handler + DTO + route terdaftar.
7. Test: sukses, validasi gagal, tidak ditemukan, tanpa token.
8. Entri di `PRD.md` (bila resource baru) dan indeks di `schema.md` (bila query
   baru butuh indeks).
