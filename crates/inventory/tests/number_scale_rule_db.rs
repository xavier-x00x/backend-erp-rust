//! Aturan keras angka: kuantitas `DECIMAL(15,3)`, persentase dan uang
//! `DECIMAL(...,2)`.
//!
//! Uji ini membaca `information_schema` pada `noto_test`. Uji gagal bila ada
//! kolom yang melanggar aturan di `docs/parity.md`, atau bila kolom lama di
//! daftar pengecualian sudah dimigrasikan tetapi masih terdaftar.

use serial_test::serial;
use sqlx::{MySqlPool, Row};

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";

/// Kolom kuantitas lama yang masih `INT`. Hapus entri saat modulnya
/// dimigrasikan (lihat `docs/decimal-migration-plan.md`).
const LEGACY_INT_QUANTITIES: &[(&str, &str)] = &[
    ("goods_receipt_items", "quantity"),
    ("goods_receipt_items", "rejected_quantity"),
    ("pos_invoice_items", "quantity"),
    ("pos_return_items", "quantity"),
    ("product_suppliers", "max_stock_quantity"),
    ("product_suppliers", "min_order_quantity"),
    ("product_suppliers", "safety_stock_quantity"),
    ("products", "stock_quantity"),
    ("promotion_usage_logs", "qty_used"),
    ("purchase_invoice_items", "quantity"),
    ("purchase_order_items", "quantity"),
    ("purchase_order_plannings", "current_stock"),
    ("purchase_order_plannings", "order_qty"),
    ("purchase_order_plannings", "recommended_order_qty"),
    ("purchase_order_plannings", "safety_stock"),
    ("purchase_return_items", "quantity"),
    ("store_product_assortments", "display_facing_qty"),
];

/// Pengecualian aturan yang disengaja.
const EXCEPTIONS: &[(&str, &str)] = &[
    // Faktor konversi satuan, bukan kuantitas, uang, atau persentase.
    ("product_uom_conversions", "conversion_rate"),
];

struct Column {
    table: String,
    name: String,
    data_type: String,
    scale: Option<i64>,
}

fn is_quantity(column: &str) -> bool {
    let name = column.to_ascii_lowercase();
    name.ends_with("_qty")
        || name.contains("quantity")
        || name.starts_with("qty")
        || name.ends_with("_stock")
        || name == "average_daily_sales"
}

fn is_percent(column: &str) -> bool {
    let name = column.to_ascii_lowercase();
    name.contains("pct") || name.contains("percent") || name.ends_with("_rate") || name == "rate"
}

fn is_money(column: &str) -> bool {
    let name = column.to_ascii_lowercase();
    const SUFFIXES: [&str; 12] = [
        "_price",
        "_amount",
        "_cost",
        "_value",
        "_debit",
        "_credit",
        "_cash",
        "_subtotal",
        "_burden",
        "_tax",
        "_refund",
        "_sales",
    ];
    const NAMES: [&str; 8] = [
        "price", "cost", "value", "subtotal", "debit", "credit", "cash", "tax",
    ];
    SUFFIXES.iter().any(|suffix| name.ends_with(suffix)) || NAMES.contains(&name.as_str())
}

fn listed(list: &[(&str, &str)], table: &str, column: &str) -> bool {
    list.contains(&(table, column))
}

async fn load_columns(pool: &MySqlPool) -> Vec<Column> {
    let rows = sqlx::query(
        "SELECT TABLE_NAME, COLUMN_NAME, DATA_TYPE, CAST(NUMERIC_SCALE AS SIGNED) AS NUMERIC_SCALE
         FROM information_schema.COLUMNS
         WHERE TABLE_SCHEMA = DATABASE()
         ORDER BY TABLE_NAME, ORDINAL_POSITION",
    )
    .fetch_all(pool)
    .await
    .expect("information_schema");

    rows.into_iter()
        .map(|row| Column {
            table: row.get::<String, _>("TABLE_NAME"),
            name: row.get::<String, _>("COLUMN_NAME"),
            data_type: row.get::<String, _>("DATA_TYPE"),
            scale: row.get::<Option<i64>, _>("NUMERIC_SCALE"),
        })
        .collect()
}

#[tokio::test]
#[serial]
async fn schema_follows_hard_number_scale_rule() {
    let pool = MySqlPool::connect(TEST_DATABASE_URL).await.expect("db");
    let columns = load_columns(&pool).await;
    assert!(!columns.is_empty(), "skema kosong");

    let mut violations = Vec::new();
    for column in &columns {
        let table = column.table.as_str();
        let name = column.name.as_str();
        if listed(EXCEPTIONS, table, name) {
            continue;
        }
        if is_quantity(name) {
            if column.data_type == "decimal" && column.scale == Some(3) {
                continue;
            }
            if column.data_type.starts_with("int") && listed(LEGACY_INT_QUANTITIES, table, name) {
                continue;
            }
            violations.push(format!(
                "{table}.{name} = {} ({:?}), kuantitas harus DECIMAL(15,3)",
                column.data_type, column.scale
            ));
            continue;
        }
        let expected_percent = is_percent(name);
        if expected_percent || is_money(name) {
            if column.data_type == "decimal" && column.scale == Some(2) {
                continue;
            }
            let kind = if expected_percent {
                "persentase"
            } else {
                "uang"
            };
            violations.push(format!(
                "{table}.{name} = {} ({:?}), {kind} harus dua angka desimal",
                column.data_type, column.scale
            ));
        }
    }

    for (table, name) in LEGACY_INT_QUANTITIES {
        let column = columns
            .iter()
            .find(|c| c.table == *table && c.name == *name)
            .unwrap_or_else(|| panic!("{table}.{name} tidak ada; perbarui daftar"));
        if !column.data_type.starts_with("int") {
            violations.push(format!(
                "{table}.{name} sudah {}; hapus dari LEGACY_INT_QUANTITIES",
                column.data_type
            ));
        }
    }

    assert!(
        violations.is_empty(),
        "aturan skala angka dilanggar:\n{}",
        violations.join("\n")
    );
}
