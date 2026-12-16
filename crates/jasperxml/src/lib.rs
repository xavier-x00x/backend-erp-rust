//! Parser JRXML dan pembuat PDF sederhana untuk laporan PO.
//!
//! Cakupan mengikuti `go-modular-monolith/pkg/go-jasperxml`: band, elemen teks,
//! garis, kotak, elips, dan barcode (hanya diurai), ekspresi field/parameter/
//! variabel, serta pemformatan angka ribuan.

pub mod expression;
pub mod parser;
pub mod pdf;

pub use parser::{
    Band, Element, Field, JasperReport, Parameter, Variable, parse_jrxml, parse_jrxml_file,
};
pub use pdf::generate_pdf;

use std::{io, path::Path};

/// Satu baris data yang diberikan ke template.
pub type ReportRow = serde_json::Map<String, serde_json::Value>;
/// Parameter template (mis. `COMPANY_NAME`).
pub type ReportParams = serde_json::Map<String, serde_json::Value>;

#[derive(Debug, thiserror::Error)]
pub enum JasperXmlError {
    #[error("gagal membaca template: {0}")]
    Io(#[from] io::Error),
    #[error("JRXML tidak valid: {0}")]
    InvalidXml(String),
    #[error("ekspresi tidak valid: {0}")]
    Expression(String),
}

/// Baca template JRXML dari file lalu buat PDF.
pub fn generate_from_template_file(
    path: impl AsRef<Path>,
    data: &[ReportRow],
    params: &ReportParams,
) -> Result<Vec<u8>, JasperXmlError> {
    let report = parse_jrxml_file(path)?;
    generate_pdf(&report, data, params)
}
