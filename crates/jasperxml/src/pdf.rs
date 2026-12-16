//! Pembuat PDF untuk [`JasperReport`].
//!
//! Menulis PDF 1.4 secara langsung memakai font standar Helvetica (biasa, tebal,
//! miring, tebal-miring) sehingga tidak butuh crate PDF eksternal. Tata letak
//! mengikuti `template_generator.go`: semua ukuran JRXML dalam poin, band
//! diletakkan berurutan dari atas, dan band pindah halaman bila tidak muat.

use crate::{
    Band, Element, JasperReport, JasperXmlError, ReportParams, ReportRow, expression::evaluate,
};

/// Buat PDF dari template dan data baris.
pub fn generate_pdf(
    report: &JasperReport,
    data: &[ReportRow],
    params: &ReportParams,
) -> Result<Vec<u8>, JasperXmlError> {
    if data.is_empty() {
        return Ok(Vec::new());
    }
    Generator::new(report, params).generate(data)
}

struct Generator<'a> {
    report: &'a JasperReport,
    params: &'a ReportParams,
    page_w: f64,
    page_h: f64,
    left: f64,
    bottom: f64,
    top: f64,
    pages: Vec<Vec<u8>>,
    content: Vec<u8>,
    started: bool,
    cursor_y: f64,
    content_top: f64,
}

impl<'a> Generator<'a> {
    fn new(report: &'a JasperReport, params: &'a ReportParams) -> Self {
        let page_w = if report.page_width > 0 {
            report.page_width as f64
        } else {
            595.0
        };
        let page_h = if report.page_height > 0 {
            report.page_height as f64
        } else {
            842.0
        };
        Self {
            report,
            params,
            page_w,
            page_h,
            left: report.left_margin as f64,
            bottom: report.bottom_margin as f64,
            top: report.top_margin as f64,
            pages: Vec::new(),
            content: Vec::new(),
            started: false,
            cursor_y: report.top_margin as f64,
            content_top: report.top_margin as f64,
        }
    }

    fn generate(mut self, data: &[ReportRow]) -> Result<Vec<u8>, JasperXmlError> {
        self.add_page();
        self.cursor_y = self.top;
        let report = self.report;
        let first = &data[0];

        if let Some(band) = report.title.clone() {
            self.render_band(&band, first, first, 1, false)?;
        }
        if let Some(band) = report.page_header.clone() {
            self.render_band(&band, first, first, 1, false)?;
        }
        if let Some(band) = report.column_header.clone() {
            self.render_band(&band, first, first, 1, false)?;
        }
        self.content_top = self.cursor_y;
        for (idx, row) in data.iter().enumerate() {
            if let Some(band) = report.detail.clone() {
                self.render_band(&band, row, first, idx + 1, true)?;
            }
        }
        if let Some(band) = report.column_footer.clone() {
            self.render_band(&band, first, first, 1, false)?;
        }
        if let Some(band) = report.summary.clone() {
            self.render_band(&band, first, first, 1, false)?;
        }
        if let Some(band) = report.page_footer.clone() {
            let height = band.height as f64;
            self.cursor_y = self.page_h - self.bottom - height;
            self.render_band(&band, first, first, 1, false)?;
        }

        Ok(self.build_pdf())
    }

    fn add_page(&mut self) {
        if self.started {
            self.pages.push(std::mem::take(&mut self.content));
        } else {
            self.started = true;
        }
    }

    fn render_band(
        &mut self,
        band: &Band,
        row: &ReportRow,
        first_row: &ReportRow,
        row_index: usize,
        repeat_headers: bool,
    ) -> Result<(), JasperXmlError> {
        let mut evaluated: Vec<(String, f64)> = Vec::with_capacity(band.elements.len());
        let mut max_y = 0.0f64;

        for elem in &band.elements {
            let text = match elem.kind.as_str() {
                "textField" => evaluate(&elem.text, row, self.params, row_index, &elem.pattern)?,
                "staticText" => elem.text.clone(),
                _ => String::new(),
            };

            let mut calc_h = elem.height as f64;
            if elem.stretch
                && !text.is_empty()
                && (elem.kind == "textField" || elem.kind == "staticText")
            {
                let font_size = font_size(elem);
                let bold = is_bold(font_id(elem));
                let lines = wrap_text(&text, elem.width as f64, font_size, bold);
                if !lines.is_empty() {
                    let line_h = font_size * 1.15;
                    calc_h = line_h * lines.len() as f64 + 4.25;
                    if calc_h < elem.height as f64 {
                        calc_h = elem.height as f64;
                    }
                }
            }

            let elem_bottom = elem.y as f64 + calc_h;
            if elem_bottom > max_y {
                max_y = elem_bottom;
            }
            evaluated.push((text, calc_h));
        }

        let mut band_height = band.height as f64;
        if max_y > band_height {
            band_height = max_y;
        }

        if self.cursor_y + band_height > self.page_h - self.bottom + 0.1
            && self.cursor_y > self.content_top + 0.1
        {
            self.add_page();
            self.cursor_y = self.top;
            if repeat_headers {
                if let Some(header) = self.report.page_header.clone() {
                    self.render_band(&header, first_row, first_row, 1, false)?;
                }
                if let Some(header) = self.report.column_header.clone() {
                    self.render_band(&header, first_row, first_row, 1, false)?;
                }
            }
            self.content_top = self.cursor_y;
        }

        let current_y = self.cursor_y;
        for (index, elem) in band.elements.iter().enumerate() {
            let (text, calc_h) = &evaluated[index];
            let mut height = *calc_h;
            if elem.stretch_type == "RelativeToTallestObject" {
                let max_possible = band_height - elem.y as f64;
                if max_possible > height {
                    height = max_possible;
                }
            }
            self.render_element(elem, text, height, current_y);
        }

        self.cursor_y = current_y + band_height;
        Ok(())
    }

    fn render_element(&mut self, elem: &Element, text: &str, height: f64, current_y: f64) {
        let x = self.left + elem.x as f64;
        let y = current_y + elem.y as f64;
        let width = elem.width as f64;

        if elem.mode == "Opaque" && !elem.back_color.is_empty() && elem.kind != "ellipse" {
            let (r, g, b) = hex_to_rgb(&elem.back_color);
            self.emit(&format!(
                "{:.4} {:.4} {:.4} rg\n",
                f64::from(r) / 255.0,
                f64::from(g) / 255.0,
                f64::from(b) / 255.0
            ));
            self.fill_rect(x, y, width, height);
            self.emit("0 0 0 rg\n");
        }

        match elem.kind.as_str() {
            "textField" | "staticText" => {
                self.draw_text_element(elem, text, x, y, width, height);
            }
            "line" => {
                let x2 = x + width;
                let y2 = if elem.height > 0 {
                    y + elem.height as f64
                } else {
                    y
                };
                let line_width = if elem.border_width > 0.0 {
                    elem.border_width
                } else {
                    0.5
                };
                self.emit(&format!("{line_width:.2} w\n"));
                self.stroke_line(x, y, x2, y2);
            }
            "rectangle" => {
                let line_width = if elem.border_width > 0.0 {
                    elem.border_width
                } else {
                    0.5
                };
                self.emit(&format!("{line_width:.2} w\n"));
                self.stroke_rect(x, y, width, height);
            }
            "ellipse" => {
                let line_width = if elem.border_width > 0.0 {
                    elem.border_width
                } else {
                    0.5
                };
                self.emit(&format!("{line_width:.2} w\n"));
                self.ellipse(x, y, width, height);
            }
            _ => {}
        }
    }

    fn draw_text_element(
        &mut self,
        elem: &Element,
        text: &str,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    ) {
        let font_id = font_id(elem);
        let size = font_size(elem);

        if !elem.border.is_empty() {
            let line_width = if elem.border_width > 0.0 {
                elem.border_width
            } else {
                0.2
            };
            self.emit(&format!("{line_width:.2} w\n"));
            self.draw_border(&elem.border, x, y, width, height);
        }

        let line_height = size * 1.15;
        let (align, valign) = (elem.align.as_str(), elem.valign.as_str());
        if elem.stretch && !text.is_empty() {
            let lines = wrap_text(text, width, size, is_bold(font_id));
            let block_height = line_height * lines.len() as f64;
            let start_y = match valign {
                "Middle" => y + (height - block_height) / 2.0,
                "Bottom" => y + height - block_height - PAD,
                _ => y + PAD,
            };
            for (index, line) in lines.iter().enumerate() {
                let top = start_y + index as f64 * line_height;
                self.draw_text_line(x, top, width, line, align, font_id, size);
            }
        } else {
            let start_y = match valign {
                "Middle" => y + (height - line_height) / 2.0,
                "Bottom" => y + height - line_height - PAD,
                _ => y + PAD,
            };
            self.draw_text_line(x, start_y, width, text, align, font_id, size);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_text_line(
        &mut self,
        x: f64,
        top: f64,
        width: f64,
        text: &str,
        align: &str,
        font_id: u8,
        size: f64,
    ) {
        if text.is_empty() {
            return;
        }
        let text_w = text_width(text, size, is_bold(font_id));
        let draw_x = match align {
            "Center" => x + (width - text_w) / 2.0,
            "Right" => x + width - text_w,
            _ => x,
        };
        let baseline_from_top = top + size * 0.8;
        let pdf_y = self.page_h - baseline_from_top;
        let command = format!("BT /F{font_id} {size:.2} Tf 1 0 0 1 {draw_x:.2} {pdf_y:.2} Tm (");
        self.content.extend_from_slice(command.as_bytes());
        self.content.extend(pdf_escape(text));
        self.content.extend_from_slice(b") Tj ET\n");
    }

    fn draw_border(&mut self, border: &str, x: f64, y: f64, width: f64, height: f64) {
        if border == "1" {
            self.stroke_rect(x, y, width, height);
            return;
        }
        if border.contains('T') {
            self.stroke_line(x, y, x + width, y);
        }
        if border.contains('B') {
            self.stroke_line(x, y + height, x + width, y + height);
        }
        if border.contains('L') {
            self.stroke_line(x, y, x, y + height);
        }
        if border.contains('R') {
            self.stroke_line(x + width, y, x + width, y + height);
        }
    }

    fn fill_rect(&mut self, x: f64, y_top: f64, width: f64, height: f64) {
        let y = self.page_h - y_top - height;
        self.emit(&format!("{x:.2} {y:.2} {width:.2} {height:.2} re f\n"));
    }

    fn stroke_rect(&mut self, x: f64, y_top: f64, width: f64, height: f64) {
        let y = self.page_h - y_top - height;
        self.emit(&format!("{x:.2} {y:.2} {width:.2} {height:.2} re S\n"));
    }

    fn stroke_line(&mut self, x1: f64, y1_top: f64, x2: f64, y2_top: f64) {
        let y1 = self.page_h - y1_top;
        let y2 = self.page_h - y2_top;
        self.emit(&format!("{x1:.2} {y1:.2} m {x2:.2} {y2:.2} l S\n"));
    }

    fn ellipse(&mut self, x: f64, y_top: f64, width: f64, height: f64) {
        let rx = width / 2.0;
        let ry = height / 2.0;
        let cx = x + rx;
        let cy_top = y_top + ry;
        let cy = self.page_h - cy_top;
        let k = 0.552_284_75_f64;
        let kx = rx * k;
        let ky = ry * k;
        // PDF y naik ke atas: titik atas = cy + ry, bawah = cy - ry.
        self.emit(&format!(
            "{:.2} {:.2} m\n\
             {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c\n\
             {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c\n\
             {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c\n\
             {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c\nS\n",
            cx,
            cy + ry,
            cx + kx,
            cy + ry,
            cx + rx,
            cy + ky,
            cx + rx,
            cy,
            cx + rx,
            cy - ky,
            cx + kx,
            cy - ry,
            cx,
            cy - ry,
            cx - kx,
            cy - ry,
            cx - rx,
            cy - ky,
            cx - rx,
            cy,
            cx - rx,
            cy + ky,
            cx - kx,
            cy + ry,
            cx,
            cy + ry,
        ));
    }

    fn emit(&mut self, text: &str) {
        self.content.extend_from_slice(text.as_bytes());
    }

    fn build_pdf(mut self) -> Vec<u8> {
        self.pages.push(std::mem::take(&mut self.content));
        let page_count = self.pages.len();
        let total_objects = 6 + page_count * 2;
        let mut out: Vec<u8> = Vec::new();
        out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
        let mut offsets = vec![0usize; total_objects + 1];

        let write_object = |out: &mut Vec<u8>, offsets: &mut [usize], id: usize, body: &[u8]| {
            offsets[id] = out.len();
            out.extend_from_slice(format!("{id} 0 obj\n").as_bytes());
            out.extend_from_slice(body);
            out.extend_from_slice(b"\nendobj\n");
        };

        write_object(
            &mut out,
            &mut offsets,
            1,
            b"<< /Type /Catalog /Pages 2 0 R >>",
        );
        let mut kids = String::new();
        for index in 0..page_count {
            let page_id = 7 + index * 2;
            kids.push_str(&format!("{page_id} 0 R "));
        }
        let pages_body = format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids.trim_end(),
            page_count
        );
        write_object(&mut out, &mut offsets, 2, pages_body.as_bytes());

        let fonts = [
            (3usize, "Helvetica"),
            (4usize, "Helvetica-Bold"),
            (5usize, "Helvetica-Oblique"),
            (6usize, "Helvetica-BoldOblique"),
        ];
        for (id, name) in fonts {
            let body = format!(
                "<< /Type /Font /Subtype /Type1 /BaseFont /{name} /Encoding /WinAnsiEncoding >>"
            );
            write_object(&mut out, &mut offsets, id, body.as_bytes());
        }

        for (index, content) in self.pages.iter().enumerate() {
            let page_id = 7 + index * 2;
            let content_id = page_id + 1;
            let page_body = format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] \
                 /Resources << /Font << /F1 3 0 R /F2 4 0 R /F3 5 0 R /F4 6 0 R >> >> \
                 /Contents {content_id} 0 R >>",
                self.page_w, self.page_h
            );
            write_object(&mut out, &mut offsets, page_id, page_body.as_bytes());

            let mut stream = Vec::new();
            stream
                .extend_from_slice(format!("<< /Length {} >>\nstream\n", content.len()).as_bytes());
            stream.extend_from_slice(content);
            stream.extend_from_slice(b"\nendstream");
            write_object(&mut out, &mut offsets, content_id, &stream);
        }

        let xref_offset = out.len();
        out.extend_from_slice(format!("xref\n0 {}\n", total_objects + 1).as_bytes());
        out.extend_from_slice(b"0000000000 65535 f \n");
        for offset in offsets.iter().skip(1).take(total_objects) {
            out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
        }
        out.extend_from_slice(
            format!(
                "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
                total_objects + 1,
                xref_offset
            )
            .as_bytes(),
        );
        out
    }
}

const PAD: f64 = 2.8346;

fn font_size(elem: &Element) -> f64 {
    if elem.font_size > 0 {
        elem.font_size as f64
    } else {
        10.0
    }
}

fn font_id(elem: &Element) -> u8 {
    let bold = elem.font_style.contains('B');
    let italic = elem.font_style.contains('I');
    match (bold, italic) {
        (true, true) => 4,
        (true, false) => 2,
        (false, true) => 3,
        (false, false) => 1,
    }
}

fn hex_to_rgb(hex: &str) -> (u8, u8, u8) {
    let hex = hex.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return (0, 0, 0);
    }
    let parse = |start: usize| u8::from_str_radix(&hex[start..start + 2], 16).unwrap_or(0);
    (parse(0), parse(2), parse(4))
}

fn pdf_escape(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '(' => out.extend_from_slice(b"\\("),
            ')' => out.extend_from_slice(b"\\)"),
            '\\' => out.extend_from_slice(b"\\\\"),
            c if (c as u32) < 128 => out.push(c as u8),
            c if (c as u32) <= 255 => out.push(c as u32 as u8),
            _ => out.push(b'?'),
        }
    }
    out
}

fn is_bold(font_id: u8) -> bool {
    font_id == 2 || font_id == 4
}

/// Lebar karakter ASCII 32..126 untuk Helvetica (satuan 1/1000 em), dari AFM.
const HELVETICA_WIDTHS: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722, 722, 667,
    611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 278, 278, 278, 469, 556, 333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500,
    222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
];

/// Lebar karakter ASCII 32..126 untuk Helvetica-Bold (satuan 1/1000 em), dari AFM.
const HELVETICA_BOLD_WIDTHS: [u16; 95] = [
    278, 333, 474, 556, 556, 889, 722, 238, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 333, 333, 584, 584, 584, 611, 975, 722, 722, 722, 722, 667,
    611, 778, 722, 278, 556, 722, 611, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 333, 278, 333, 584, 556, 333, 556, 611, 556, 611, 556, 333, 611, 611, 278, 278, 556,
    278, 889, 611, 611, 611, 611, 389, 556, 333, 611, 556, 778, 556, 556, 500, 389, 280, 389, 584,
];

fn char_width(ch: char, bold: bool) -> f64 {
    let code = ch as u32;
    if (32..=126).contains(&code) {
        let index = (code - 32) as usize;
        let units = if bold {
            HELVETICA_BOLD_WIDTHS[index]
        } else {
            HELVETICA_WIDTHS[index]
        };
        f64::from(units) / 1000.0
    } else {
        0.556
    }
}

fn text_width(text: &str, size: f64, bold: bool) -> f64 {
    text.chars().map(|ch| char_width(ch, bold)).sum::<f64>() * size
}

fn wrap_text(text: &str, max_width: f64, size: f64, bold: bool) -> Vec<String> {
    let max_width = max_width.max(size);
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut current = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if current.is_empty() {
                word.to_string()
            } else {
                format!("{current} {word}")
            };
            if text_width(&candidate, size, bold) <= max_width {
                current = candidate;
                continue;
            }
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }
            if text_width(word, size, bold) <= max_width {
                current = word.to_string();
            } else {
                let mut chunk = String::new();
                for ch in word.chars() {
                    let mut trial = chunk.clone();
                    trial.push(ch);
                    if !chunk.is_empty() && text_width(&trial, size, bold) > max_width {
                        lines.push(std::mem::take(&mut chunk));
                    }
                    chunk.push(ch);
                }
                current = chunk;
            }
        }
        lines.push(current);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persegi_digambar_sebagai_rectangle() {
        let report = JasperReport {
            page_width: 100,
            page_height: 100,
            detail: Some(Band {
                height: 20,
                elements: vec![Element {
                    kind: "rectangle".into(),
                    width: 10,
                    height: 10,
                    ..Default::default()
                }],
                ..Default::default()
            }),
            ..Default::default()
        };
        let pdf = generate_pdf(&report, &[ReportRow::new()], &ReportParams::new()).expect("PDF");
        assert!(String::from_utf8_lossy(&pdf).contains("re S"));
    }

    #[test]
    fn bungkus_teks_mengikuti_lebar() {
        let lines = wrap_text("Barang A yang namanya panjang sekali", 60.0, 8.0, false);
        assert!(lines.len() > 1);
        for line in lines {
            assert!(text_width(&line, 8.0, false) <= 60.0);
        }
    }

    #[test]
    fn lebar_helvetica_mengikuti_afm() {
        assert!((text_width("i", 1000.0, false) - 222.0).abs() < 0.01);
        assert!((text_width("m", 1000.0, false) - 833.0).abs() < 0.01);
        assert!((text_width("M", 1000.0, true) - 833.0).abs() < 0.01);
    }
}
