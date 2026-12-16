//! Buat file PDF contoh dari `templates/PO_Template.jrxml`.
//!
//! Jalankan: `cargo run -p jasperxml --example contoh_po -- [output.pdf] [jumlah_item]`

use jasperxml::{ReportParams, ReportRow, generate_from_template_file};
use serde_json::{Value, json};
use std::{env, fs, path::PathBuf};

const SAMPLE_ITEMS: [(&str, i64, i64, &str); 3] = [
    ("Semen Portland 50 kg", 40, 240_000, "SAK"),
    (
        "Besi Beton Ulir 12 mm x 12 m (standar SNI)",
        25,
        98_500,
        "BTG",
    ),
    ("Cat Tembok Interior 20 kg Warna Putih", 12, 315_000, "PAIL"),
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let output = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("contoh_po.pdf"));
    let item_count: usize = match args.next() {
        Some(value) => value.parse()?,
        None => SAMPLE_ITEMS.len(),
    };
    let template =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../templates/PO_Template.jrxml");

    let mut items = Vec::with_capacity(item_count);
    for index in 0..item_count {
        let (name, qty, price, sat) = SAMPLE_ITEMS[index % SAMPLE_ITEMS.len()];
        items.push((
            format!("{} - {}", name, index + 1),
            qty + index as i64,
            price,
            sat,
        ));
    }

    let subtotal: i64 = items.iter().map(|(_, qty, price, _)| qty * price).sum();
    let ppn = subtotal * 11 / 100;
    let grandtotal = subtotal + ppn;

    let mut rows = Vec::new();
    for (index, (nama, qty, harga, sat)) in items.iter().enumerate() {
        let total = qty * harga;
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
        row.insert("namaItem".into(), Value::String(nama.clone()));
        row.insert("qty".into(), json!(qty.to_string()));
        row.insert("harga".into(), json!(harga.to_string()));
        row.insert("total".into(), json!(total.to_string()));
        row.insert("sat".into(), Value::String((*sat).into()));
        row.insert("subtotal".into(), json!(subtotal.to_string()));
        row.insert("diskon".into(), json!("0"));
        row.insert("ppn".into(), json!(ppn.to_string()));
        row.insert("grandtotal".into(), json!(grandtotal.to_string()));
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
