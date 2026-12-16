//! Kontrak pembuat PDF dari template JRXML.

use serde_json::{Map, Value};
use shared::error::AppError;

pub type ReportRow = Map<String, Value>;
pub type ReportParams = Map<String, Value>;

pub trait PdfGenerator: Send + Sync {
    /// Buat PDF dari file template JRXML dan baris data laporan.
    fn generate_from_template(
        &self,
        template_path: &str,
        data: &[ReportRow],
        params: &ReportParams,
    ) -> Result<Vec<u8>, AppError>;
}
