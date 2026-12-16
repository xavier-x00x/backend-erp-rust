//! Test parser dan pembuat PDF untuk template PO bawaan.

use jasperxml::{ReportParams, ReportRow, generate_pdf, parse_jrxml_file};
use serde_json::{Value, json};
use std::path::PathBuf;

fn template_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../templates/PO_Template.jrxml")
}

fn sample_row() -> ReportRow {
    let value = json!({
        "no": "PO/2608/00001",
        "tanggal": "17 August 2026",
        "supplier": "PT Maju Jaya",
        "alamat": "Jl. Merdeka 45",
        "telp": "08123456789",
        "email": "supplier@example.com",
        "store": "Toko Pusat",
        "store_address": "Jl. Sudirman 1",
        "expected_delivery": "20 August 2026",
        "namaItem": "Barang A",
        "qty": 10,
        "harga": 10000,
        "total": 100000,
        "sat": "PCS",
        "subtotal": "100000",
        "diskon": "0",
        "ppn": "0",
        "grandtotal": "100000",
        "paymentTerms": 30,
        "paymentMode": "TRANSFER",
        "approvedBy": "Manager",
        "notes": "Segera kirim",
        "rowNum": 1
    });
    match value {
        Value::Object(map) => map,
        _ => unreachable!("data contoh harus objek"),
    }
}

#[test]
fn parser_membaca_template_po() {
    let report = parse_jrxml_file(template_path()).expect("template harus terbaca");

    assert_eq!(report.name, "PurchaseOrder");
    assert_eq!(report.page_width, 595);
    assert_eq!(report.page_height, 842);
    assert_eq!(report.left_margin, 30);
    assert_eq!(report.top_margin, 20);
    assert!(report.fields.iter().any(|field| field.name == "no"));
    assert!(report.fields.iter().any(|field| field.name == "namaItem"));
    let title = report.title.as_ref().expect("title ada");
    assert_eq!(title.height, 215);
    let line = title
        .elements
        .iter()
        .find(|element| element.kind == "line")
        .expect("garis ada");
    assert_eq!(line.border_width, 0.5);
    let header = report.column_header.as_ref().expect("columnHeader ada");
    assert_eq!(header.elements.len(), 6);
    assert!(
        header
            .elements
            .iter()
            .all(|element| element.kind == "staticText")
    );
    let detail = report.detail.as_ref().expect("detail ada");
    assert_eq!(detail.elements.len(), 6);
    assert!(detail.elements[1].stretch);
    assert_eq!(detail.elements[1].pattern, "");
    assert_eq!(detail.elements[2].pattern, "#,##0");
    let summary = report.summary.as_ref().expect("summary ada");
    assert!(
        summary
            .elements
            .iter()
            .all(|element| element.y + element.height <= summary.height)
    );
    let total = summary
        .elements
        .iter()
        .find(|element| element.border == "TB")
        .expect("kotak TOTAL ada");
    assert_eq!(total.border_width, 1.0);
}

#[test]
fn generator_menghasilkan_pdf_dengan_isi_po() {
    let report = parse_jrxml_file(template_path()).expect("template terbaca");
    let mut params = ReportParams::new();
    params.insert("COMPANY_NAME".into(), json!("PT Contoh"));

    let pdf = generate_pdf(&report, &[sample_row()], &params).expect("PDF dibuat");

    assert!(pdf.starts_with(b"%PDF-1.4"));
    let text = String::from_utf8_lossy(&pdf);
    assert!(text.contains("PURCHASE ORDER"));
    assert!(text.contains("PT Contoh"));
    assert!(text.contains("PO/2608/00001"));
    assert!(text.contains("PT Maju Jaya"));
    assert!(text.contains("Barang A"));
    assert!(text.contains("10.000"));
    assert!(text.contains("100.000"));
    assert!(text.contains("20 August 2026"));
    assert!(text.contains("Segera kirim"));
    assert!(text.contains("Payment Terms: 30 days"));
}

#[test]
fn header_kolom_diulang_di_halaman_berikutnya() {
    let report = parse_jrxml_file(template_path()).expect("template terbaca");
    let rows: Vec<ReportRow> = (0..40)
        .map(|index| {
            let mut row = sample_row();
            row.insert("namaItem".into(), json!(format!("Barang {}", index + 1)));
            row
        })
        .collect();

    let pdf = generate_pdf(&report, &rows, &ReportParams::new()).expect("PDF dibuat");
    let text = String::from_utf8_lossy(&pdf);

    assert!(text.matches("Nama Produk").count() >= 2);
    assert_eq!(text.matches("PURCHASE ORDER").count(), 1);
}

#[test]
fn data_kosong_menghasilkan_pdf_kosong() {
    let report = parse_jrxml_file(template_path()).expect("template terbaca");
    let pdf = generate_pdf(&report, &[], &ReportParams::new()).expect("tidak error");
    assert!(pdf.is_empty());
}
