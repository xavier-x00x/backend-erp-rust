//! Penjaga agar sisa stok lama tidak kembali.
//!
//! Kolom agregat `products.stock_quantity` dan port `StockRepository` sudah
//! dihapus (migrasi `0039`). Uji ini gagal bila keduanya muncul lagi.

use std::path::{Path, PathBuf};

use serial_test::serial;
use sqlx::MySqlPool;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";

#[tokio::test]
#[serial]
async fn products_stock_quantity_column_is_gone() {
    let pool = MySqlPool::connect(TEST_DATABASE_URL).await.expect("db");
    let count: i64 = sqlx::query_scalar(
        "SELECT CAST(COUNT(*) AS SIGNED) FROM information_schema.COLUMNS
         WHERE TABLE_SCHEMA = DATABASE()
           AND TABLE_NAME = 'products'
           AND COLUMN_NAME = 'stock_quantity'",
    )
    .fetch_one(&pool)
    .await
    .expect("information_schema");

    assert_eq!(
        count, 0,
        "products.stock_quantity muncul lagi; stok hanya boleh di inventory_stocks"
    );
}

#[test]
fn legacy_stock_repository_port_is_gone() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("root workspace");
    let mut files = Vec::new();
    for dir in ["crates", "apps"] {
        collect_rust_files(&root.join(dir), &mut files);
    }

    let forbidden = [
        "trait StockRepository",
        "fn add_stock(",
        "fn reduce_stock(",
        "products.stock_quantity",
    ];
    let mut hits = Vec::new();
    for file in files {
        if file.ends_with("legacy_stock_guard_db.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&file).expect("baca file");
        for pattern in forbidden {
            if text.contains(pattern) {
                hits.push(format!("{}: {pattern}", file.display()));
            }
        }
    }

    assert!(
        hits.is_empty(),
        "sisa jalur stok lama ditemukan:\n{}",
        hits.join("\n")
    );
}

fn collect_rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name == "target") {
                continue;
            }
            collect_rust_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}
