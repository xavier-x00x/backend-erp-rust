//! Parser JRXML menjadi struktur [`JasperReport`].
//!
//! Parser mengikuti perilaku `pkg/go-jasperxml/parser/jrxml.go`: membaca atribut
//! laporan, band utama, field, parameter, variabel, dan elemen di dalam band.

use crate::JasperXmlError;
use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct JasperReport {
    pub name: String,
    pub page_width: i32,
    pub page_height: i32,
    pub column_width: i32,
    pub left_margin: i32,
    pub right_margin: i32,
    pub top_margin: i32,
    pub bottom_margin: i32,
    pub title: Option<Band>,
    pub page_header: Option<Band>,
    pub column_header: Option<Band>,
    pub detail: Option<Band>,
    pub column_footer: Option<Band>,
    pub page_footer: Option<Band>,
    pub summary: Option<Band>,
    pub background: Option<Band>,
    pub fields: Vec<Field>,
    pub parameters: Vec<Parameter>,
    pub variables: Vec<Variable>,
}

#[derive(Debug, Clone, Default)]
pub struct Band {
    pub height: i32,
    pub split_type: String,
    pub elements: Vec<Element>,
}

#[derive(Debug, Clone, Default)]
pub struct Element {
    pub kind: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub text: String,
    pub pattern: String,
    pub font_name: String,
    pub font_size: i32,
    pub font_style: String,
    pub align: String,
    pub valign: String,
    pub border: String,
    pub border_width: f64,
    pub stretch: bool,
    pub stretch_type: String,
    pub back_color: String,
    pub mode: String,
    pub barcode_type: String,
    pub barcode_expression: String,
}

#[derive(Debug, Clone, Default)]
pub struct Field {
    pub name: String,
    pub class: String,
}

#[derive(Debug, Clone, Default)]
pub struct Parameter {
    pub name: String,
    pub class: String,
}

#[derive(Debug, Clone, Default)]
pub struct Variable {
    pub name: String,
    pub class: String,
    pub calculation: String,
}

const BAND_NAMES: [&str; 8] = [
    "title",
    "pageHeader",
    "columnHeader",
    "detail",
    "columnFooter",
    "pageFooter",
    "summary",
    "background",
];

const ELEMENT_NAMES: [&str; 6] = [
    "textField",
    "staticText",
    "line",
    "rectangle",
    "ellipse",
    "componentElement",
];

const BARCODE_NAMES: [&str; 9] = [
    "Code128",
    "Code39",
    "QRCode",
    "DataMatrix",
    "EAN128",
    "EAN13",
    "EAN8",
    "UPCA",
    "UPCE",
];

/// Urai isi file JRXML.
pub fn parse_jrxml_file(path: impl AsRef<Path>) -> Result<JasperReport, JasperXmlError> {
    let xml = std::fs::read_to_string(path)?;
    parse_jrxml(&xml)
}

/// Urai teks JRXML.
pub fn parse_jrxml(xml: &str) -> Result<JasperReport, JasperXmlError> {
    let root = parse_xml(xml)?;
    if root.name != "jasperReport" {
        return Err(JasperXmlError::InvalidXml(format!(
            "akar harus jasperReport, bukan {}",
            root.name
        )));
    }

    let mut report = JasperReport {
        name: attr(&root, "name").unwrap_or_default(),
        page_width: int_attr(&root, "pageWidth"),
        page_height: int_attr(&root, "pageHeight"),
        column_width: int_attr(&root, "columnWidth"),
        left_margin: int_attr(&root, "leftMargin"),
        right_margin: int_attr(&root, "rightMargin"),
        top_margin: int_attr(&root, "topMargin"),
        bottom_margin: int_attr(&root, "bottomMargin"),
        ..Default::default()
    };

    for child in &root.children {
        match child.name.as_str() {
            "field" => report.fields.push(Field {
                name: attr(child, "name").unwrap_or_default(),
                class: attr(child, "class").unwrap_or_default(),
            }),
            "parameter" => report.parameters.push(Parameter {
                name: attr(child, "name").unwrap_or_default(),
                class: attr(child, "class").unwrap_or_default(),
            }),
            "variable" => report.variables.push(Variable {
                name: attr(child, "name").unwrap_or_default(),
                class: attr(child, "class").unwrap_or_default(),
                calculation: attr(child, "calculation").unwrap_or_default(),
            }),
            name if BAND_NAMES.contains(&name) => {
                let Some(band_node) = child.children.iter().find(|n| n.name == "band") else {
                    continue;
                };
                let band = parse_band(band_node);
                match name {
                    "title" => report.title = Some(band),
                    "pageHeader" => report.page_header = Some(band),
                    "columnHeader" => report.column_header = Some(band),
                    "detail" => report.detail = Some(band),
                    "columnFooter" => report.column_footer = Some(band),
                    "pageFooter" => report.page_footer = Some(band),
                    "summary" => report.summary = Some(band),
                    "background" => report.background = Some(band),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    Ok(report)
}

fn parse_band(node: &Node) -> Band {
    let mut band = Band {
        height: int_attr(node, "height"),
        split_type: attr(node, "splitType").unwrap_or_default(),
        elements: Vec::new(),
    };
    for child in &node.children {
        if ELEMENT_NAMES.contains(&child.name.as_str()) {
            band.elements.push(parse_element(child));
        }
    }
    band
}

fn parse_element(node: &Node) -> Element {
    let mut element = Element {
        kind: node.name.clone(),
        ..Default::default()
    };

    if element.kind == "textField" {
        element.pattern = attr(node, "pattern").unwrap_or_default();
        if attr(node, "isStretchWithOverflow").as_deref() == Some("true") {
            element.stretch = true;
        }
    }
    if (element.kind == "textField" || element.kind == "staticText")
        && attr(node, "textAdjust").as_deref() == Some("StretchHeight")
    {
        element.stretch = true;
    }

    for child in &node.children {
        match child.name.as_str() {
            "reportElement" => {
                element.x = int_attr(child, "x");
                element.y = int_attr(child, "y");
                element.width = int_attr(child, "width");
                element.height = int_attr(child, "height");
                element.stretch_type = attr(child, "stretchType").unwrap_or_default();
                element.back_color = attr(child, "backcolor").unwrap_or_default();
                element.mode = attr(child, "mode").unwrap_or_default();
            }
            "textElement" => {
                element.align = attr(child, "textAlignment").unwrap_or_default();
                element.valign = attr(child, "verticalAlignment")
                    .or_else(|| attr(child, "vAlign"))
                    .unwrap_or_default();
                for grand in &child.children {
                    if grand.name == "font" {
                        apply_font(&mut element, grand);
                    }
                }
            }
            "font" => apply_font(&mut element, child),
            "box" => {
                for grand in &child.children {
                    apply_pen(&mut element, grand);
                }
            }
            "pen" | "topPen" | "bottomPen" | "leftPen" | "rightPen" => {
                apply_pen(&mut element, child);
            }
            "graphicElement" => {
                for grand in &child.children {
                    apply_pen(&mut element, grand);
                }
            }
            "textFieldExpression" | "text" => {
                let content = child.text.trim();
                if !content.is_empty() {
                    element.text = content.to_string();
                }
            }
            "codeExpression" => {
                element.barcode_expression = child.text.trim().to_string();
            }
            name if BARCODE_NAMES.contains(&name) => {
                element.barcode_type = name.to_string();
            }
            _ => {}
        }
    }

    element
}

fn apply_font(element: &mut Element, node: &Node) {
    if let Some(value) = attr(node, "fontName") {
        element.font_name = value;
    }
    if let Some(value) = attr(node, "size").and_then(|v| v.parse::<i32>().ok()) {
        element.font_size = value;
    }
    if attr(node, "isBold").as_deref() == Some("true") {
        element.font_style.push('B');
    }
    if attr(node, "isItalic").as_deref() == Some("true") {
        element.font_style.push('I');
    }
}

fn apply_pen(element: &mut Element, node: &Node) {
    let Some(width) = attr(node, "lineWidth") else {
        return;
    };
    if node.name == "pen" {
        if let Ok(value) = width.parse::<f64>()
            && value > 0.0
        {
            element.border = "1".to_string();
            element.border_width = value;
        }
        return;
    }
    if element.border == "1" || width == "0" || width == "0.0" {
        return;
    }
    let flag = match node.name.as_str() {
        "topPen" => 'T',
        "bottomPen" => 'B',
        "leftPen" => 'L',
        "rightPen" => 'R',
        _ => return,
    };
    if !element.border.contains(flag) {
        element.border.push(flag);
    }
    if let Ok(value) = width.parse::<f64>()
        && value > element.border_width
    {
        element.border_width = value;
    }
}

fn int_attr(node: &Node, name: &str) -> i32 {
    attr(node, name)
        .and_then(|value| value.trim().parse::<i32>().ok())
        .unwrap_or(0)
}

fn attr(node: &Node, name: &str) -> Option<String> {
    node.attrs
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| decode_entities(value))
}

// --------------------------------------------------------------------------
// Parser XML minimal: elemen, atribut, teks, CDATA, komentar, dan deklarasi.
// --------------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
struct Node {
    name: String,
    attrs: Vec<(String, String)>,
    children: Vec<Node>,
    text: String,
}

fn parse_xml(input: &str) -> Result<Node, JasperXmlError> {
    let bytes = input.as_bytes();
    let mut i = 0usize;
    let mut stack: Vec<Node> = Vec::new();
    let mut root: Option<Node> = None;

    while i < bytes.len() {
        if bytes[i] == b'<' {
            if input[i..].starts_with("<![CDATA[") {
                let Some(end) = input[i + 9..].find("]]>") else {
                    return Err(JasperXmlError::InvalidXml("CDATA tidak ditutup".into()));
                };
                let content = &input[i + 9..i + 9 + end];
                if let Some(current) = stack.last_mut() {
                    current.text.push_str(content);
                }
                i += 9 + end + 3;
                continue;
            }
            if input[i..].starts_with("<?") {
                let Some(end) = input[i + 2..].find("?>") else {
                    return Err(JasperXmlError::InvalidXml(
                        "instruksi prosesor tidak ditutup".into(),
                    ));
                };
                i += 2 + end + 2;
                continue;
            }
            if input[i..].starts_with("<!--") {
                let Some(end) = input[i + 4..].find("-->") else {
                    return Err(JasperXmlError::InvalidXml("komentar tidak ditutup".into()));
                };
                i += 4 + end + 3;
                continue;
            }
            if input[i..].starts_with("<!") {
                let Some(end) = input[i..].find('>') else {
                    return Err(JasperXmlError::InvalidXml("deklarasi tidak ditutup".into()));
                };
                i += end + 1;
                continue;
            }
            if input[i..].starts_with("</") {
                let Some(end) = input[i..].find('>') else {
                    return Err(JasperXmlError::InvalidXml(
                        "tag penutup tidak lengkap".into(),
                    ));
                };
                let name = input[i + 2..i + end].trim().to_string();
                i += end + 1;
                let Some(node) = stack.pop() else {
                    return Err(JasperXmlError::InvalidXml(format!(
                        "tag penutup tanpa pasangan: {name}"
                    )));
                };
                if node.name != name {
                    return Err(JasperXmlError::InvalidXml(format!(
                        "tag penutup {} tidak cocok dengan {}",
                        name, node.name
                    )));
                }
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                } else {
                    root = Some(node);
                }
                continue;
            }

            let Some(end) = find_tag_end(input, i) else {
                return Err(JasperXmlError::InvalidXml(
                    "tag pembuka tidak lengkap".into(),
                ));
            };
            let inner = &input[i + 1..end];
            let self_closing = inner.trim_end().ends_with('/');
            let content = inner.trim_end().trim_end_matches('/');
            let (name, attrs) = parse_tag(content)?;
            let node = Node {
                name,
                attrs,
                children: Vec::new(),
                text: String::new(),
            };
            i = end + 1;
            if self_closing {
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                } else {
                    root = Some(node);
                }
            } else {
                stack.push(node);
            }
            continue;
        }

        let next = input[i..].find('<').map(|p| i + p).unwrap_or(bytes.len());
        let raw = decode_entities(&input[i..next]);
        if let Some(current) = stack.last_mut() {
            current.text.push_str(&raw);
        }
        i = next;
    }

    if !stack.is_empty() {
        return Err(JasperXmlError::InvalidXml(format!(
            "tag {} tidak ditutup",
            stack.last().map(|n| n.name.as_str()).unwrap_or("")
        )));
    }
    root.ok_or_else(|| JasperXmlError::InvalidXml("elemen akar tidak ditemukan".into()))
}

fn find_tag_end(input: &str, start: usize) -> Option<usize> {
    let bytes = input.as_bytes();
    let mut quote: Option<u8> = None;
    let mut i = start + 1;
    while i < bytes.len() {
        let b = bytes[i];
        match quote {
            Some(q) if b == q => quote = None,
            Some(_) => {}
            None if b == b'"' || b == b'\'' => quote = Some(b),
            None if b == b'>' => return Some(i),
            None => {}
        }
        i += 1;
    }
    None
}

fn parse_tag(content: &str) -> Result<(String, Vec<(String, String)>), JasperXmlError> {
    let content = content.trim();
    let mut chars = content.char_indices();
    let mut name_end = content.len();
    for (idx, ch) in &mut chars {
        if ch.is_whitespace() {
            name_end = idx;
            break;
        }
    }
    let name = content[..name_end].to_string();
    if name.is_empty() {
        return Err(JasperXmlError::InvalidXml("nama tag kosong".into()));
    }

    let mut attrs = Vec::new();
    let mut rest = &content[name_end..];
    loop {
        rest = rest.trim_start();
        if rest.is_empty() {
            break;
        }
        let Some(eq) = rest.find('=') else {
            break;
        };
        let key = rest[..eq].trim().to_string();
        rest = rest[eq + 1..].trim_start();
        let Some(quote) = rest.chars().next() else {
            break;
        };
        if quote != '"' && quote != '\'' {
            return Err(JasperXmlError::InvalidXml(format!(
                "nilai atribut {key} harus dikutip"
            )));
        }
        rest = &rest[quote.len_utf8()..];
        let Some(end) = rest.find(quote) else {
            return Err(JasperXmlError::InvalidXml(format!(
                "atribut {key} tidak ditutup"
            )));
        };
        let value = decode_entities(&rest[..end]);
        attrs.push((key, value));
        rest = &rest[end + quote.len_utf8()..];
    }

    Ok((name, attrs))
}

fn decode_entities(input: &str) -> String {
    if !input.contains('&') {
        return input.to_string();
    }
    input
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}
