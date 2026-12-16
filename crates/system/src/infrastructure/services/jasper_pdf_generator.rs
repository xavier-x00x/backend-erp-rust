//! Implementasi [`PdfGenerator`] memakai crate `jasperxml`.

use crate::ports::pdf_generator::{PdfGenerator, ReportParams, ReportRow};
use shared::error::AppError;
use std::path::PathBuf;

/// Pembuat PDF yang membaca template JRXML dari disk.
#[derive(Debug, Default, Clone, Copy)]
pub struct JasperPdfGenerator;

impl JasperPdfGenerator {
    pub fn new() -> Self {
        Self
    }
}

impl PdfGenerator for JasperPdfGenerator {
    fn generate_from_template(
        &self,
        template_path: &str,
        data: &[ReportRow],
        params: &ReportParams,
    ) -> Result<Vec<u8>, AppError> {
        let resolved = resolve_template_path(template_path).ok_or_else(|| {
            AppError::Internal(anyhow::anyhow!(
                "template JRXML tidak ditemukan: {template_path}"
            ))
        })?;
        let report = jasperxml::parse_jrxml_file(&resolved)
            .map_err(|err| AppError::Internal(anyhow::Error::new(err)))?;
        jasperxml::generate_pdf(&report, data, params)
            .map_err(|err| AppError::Internal(anyhow::Error::new(err)))
    }
}

/// Cari template dari direktori kerja lalu naik beberapa level, sama seperti
/// `JasperPDFGenerator` di Go.
fn resolve_template_path(template_path: &str) -> Option<PathBuf> {
    let mut candidates = vec![PathBuf::from(template_path)];
    let mut prefix = String::new();
    for _ in 0..5 {
        prefix.push_str("../");
        candidates.push(PathBuf::from(format!("{prefix}{template_path}")));
    }
    candidates.into_iter().find(|path| path.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_bisa_dicari_dari_direktori_kerja() {
        let path = resolve_template_path("templates/PO_Template.jrxml")
            .expect("template harus ditemukan dari workspace");
        assert!(path.ends_with("PO_Template.jrxml"));
    }
}
