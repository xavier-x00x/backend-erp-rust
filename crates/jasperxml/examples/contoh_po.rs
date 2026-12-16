//! Buat file PDF contoh dari `templates/PO_Template.jrxml`.
//!
//! Jalankan: `cargo run -p jasperxml --example contoh_po -- [output.pdf]`

use jasperxml::{ReportParams, ReportRow, generate_from_template_file};
use serde_json::{Value, json};
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("contoh_po.pdf"));
    let template =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../templates/PO_Template.jrxml");

    let items = [
        ("Semen Portland 50 kg", 40, "240000", "9600000", "SAK"),
        (
            "Besi Beton Ulir 12 mm x 12 m (standar SNI)",
            25,
            "98500",
            "2462500",
            "BTG",
        ),
        (
            "Cat Tembok Interior 20 kg Warna Putih",
            12,
            "315000",
            "3780000",
            "PAIL",
        ),
    ];

    let subtotal = "15842500";
    let mut rows = Vec::new();
    for (index, (nama, qty, harga, total, sat)) in items.iter().enumerate() {
        let mut row = ReportRow::new();
        row.insert("no".into(), json!("PO/2612/00042"));
        row.insert("tanggal".into(), json!("16 December 2026"));
        row.insert("supplier".into(), json!("PT Sumber Bangunan Sejahtera"));
        row.insert(
            "alamat".into(),
            json!("Jl. Raya Industri No. 88, Kawasan Pergudangan Cikarang, Bekasi"),
        );
        row.insert("telp".into(), json!("021-88991234"));
        row.insert("email".into(), json!("sales@sumberbangunan.co.id"));
        row.insert("store".into(), json!("Toko Pusat"));
        row.insert("store_address".into(), json!("Jl. Sudirman No. 1, Jakarta"));
        row.insert("expected_delivery".into(), json!("22 December 2026"));
        row.insert("namaItem".into(), Value::String((*nama).into()));
        row.insert("qty".into(), json!(qty.to_string()));
        row.insert("harga".into(), json!(harga));
        row.insert("total".into(), json!(total));
        row.insert("sat".into(), Value::String((*sat).into()));
        row.insert("subtotal".into(), json!(subtotal));
        row.insert("diskon".into(), json!("0"));
        row.insert("ppn".into(), json!("1742675"));
        row.insert("grandtotal".into(), json!("17585175"));
        row.insert("paymentTerms".into(), json!(30));
        row.insert("paymentMode".into(), json!("TRANSFER"));
        row.insert("approvedBy".into(), json!("Budi Santoso"));
        row.insert(
            "notes".into(),
            json!("Kirim sebelum pukul 15.00 WIB. Barang harus sesuai spesifikasi."),
        );
        row.insert("rowNum".into(), json!(index + 1));
        rows.push(row);
    }

    let mut params = ReportParams::new();
    params.insert("COMPANY_NAME".into(), json!("PT Noto Bangun Indonesia"));
    params.insert("PREPARED_BY".into(), json!("Purchasing"));

    let pdf = generate_from_template_file(&template, &rows, &params)?;
    fs::write(&output, &pdf)?;
    println!("PDF ditulis ke {} ({} byte)", output.display(), pdf.len());
    Ok(())
}
