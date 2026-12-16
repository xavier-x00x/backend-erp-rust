//! Test pembuat PDF system dari template PO.

use serde_json::{Map, Value, json};
use shared::error::AppError;
use system::{infrastructure::JasperPdfGenerator, ports::pdf_generator::PdfGenerator};

fn row() -> Map<String, Value> {
    let mut row = Map::new();
    row.insert("no".into(), json!("PO/2608/00001"));
    row.insert("tanggal".into(), json!("17 August 2026"));
    row.insert("supplier".into(), json!("PT Maju Jaya"));
    row.insert("alamat".into(), json!("Jl. Merdeka 45"));
    row.insert("telp".into(), json!("08123456789"));
    row.insert("email".into(), json!("supplier@example.com"));
    row.insert("store".into(), json!("Toko Pusat"));
    row.insert("store_address".into(), json!("Jl. Sudirman 1"));
    row.insert("expected_delivery".into(), json!("20 August 2026"));
    row.insert("namaItem".into(), json!("Barang A"));
    row.insert("qty".into(), json!(10));
    row.insert("harga".into(), json!(10000));
    row.insert("total".into(), json!(100000));
    row.insert("sat".into(), json!("PCS"));
    row.insert("subtotal".into(), json!("100000"));
    row.insert("diskon".into(), json!("0"));
    row.insert("ppn".into(), json!("0"));
    row.insert("grandtotal".into(), json!("100000"));
    row.insert("paymentTerms".into(), json!(30));
    row.insert("paymentMode".into(), json!("TRANSFER"));
    row.insert("approvedBy".into(), json!("Manager"));
    row.insert("notes".into(), json!("Segera kirim"));
    row.insert("rowNum".into(), json!(1));
    row
}

#[test]
fn jasper_pdf_generator_menghasilkan_pdf_po() {
    let generator = JasperPdfGenerator::new();
    let pdf = generator
        .generate_from_template("templates/PO_Template.jrxml", &[row()], &Map::new())
        .map_err(|err: AppError| err.to_string())
        .expect("PDF harus dibuat");

    assert!(pdf.starts_with(b"%PDF"));
    let text = String::from_utf8_lossy(&pdf);
    assert!(text.contains("PURCHASE ORDER"));
    assert!(text.contains("PO/2608/00001"));
    assert!(text.contains("PT Maju Jaya"));
    assert!(text.contains("Barang A"));
    assert!(text.contains("10.000"));
    assert!(text.contains("Segera kirim"));
}

#[test]
fn template_hilang_menghasilkan_error() {
    let generator = JasperPdfGenerator::new();
    let result =
        generator.generate_from_template("templates/tidak-ada.jrxml", &[row()], &Map::new());
    assert!(result.is_err());
}
