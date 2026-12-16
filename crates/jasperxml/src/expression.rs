//! Evaluator ekspresi JRXML untuk template PO.
//!
//! Mendukung field `$F{}`, parameter `$P{}`, variabel `$B{}`/`$V{}`, literal
//! string/angka, `null`, operator `+`, `==`, `!=`, `&&`, `||`, `!`, ternary
//! `? :`, dan metode `.equals("")`.

use crate::{JasperXmlError, ReportParams, ReportRow};
use serde_json::Value;

/// Evaluasi satu ekspresi menjadi teks siap cetak.
///
/// `pattern` hanya berlaku untuk field yang berdiri sendiri (mis. `#,##0`).
pub fn evaluate(
    expr: &str,
    row: &ReportRow,
    params: &ReportParams,
    row_index: usize,
    pattern: &str,
) -> Result<String, JasperXmlError> {
    let expr = expr.trim().replace("<![CDATA[", "").replace("]]>", "");
    let tokens = tokenize(&expr)?;
    let mut parser = Parser { tokens, pos: 0 };
    let ast = parser.parse_ternary()?;
    if parser.pos != parser.tokens.len() {
        return Err(JasperXmlError::Expression(format!(
            "sisa token pada ekspresi: {expr}"
        )));
    }
    let ctx = Context {
        row,
        params,
        row_index,
    };
    Ok(eval(&ast, &ctx, pattern).to_text())
}

struct Context<'a> {
    row: &'a ReportRow,
    params: &'a ReportParams,
    row_index: usize,
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Field(String),
    Param(String),
    Variable(String),
    Str(String),
    Num(f64),
    Ident(String),
    Plus,
    Eq,
    NotEq,
    And,
    Or,
    Not,
    Question,
    Colon,
    LParen,
    RParen,
    Dot,
    Comma,
}

fn tokenize(input: &str) -> Result<Vec<Token>, JasperXmlError> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == '$' && i + 1 < chars.len() && chars[i + 1].is_ascii_alphabetic() {
            let kind = chars[i + 1];
            let open = i + 2;
            if open >= chars.len() || chars[open] != '{' {
                return Err(JasperXmlError::Expression(format!(
                    "token ${kind} tanpa {{"
                )));
            }
            let mut end = open + 1;
            while end < chars.len() && chars[end] != '}' {
                end += 1;
            }
            if end >= chars.len() {
                return Err(JasperXmlError::Expression(format!(
                    "kurung kurawal ${kind}{{ tidak ditutup"
                )));
            }
            let name: String = chars[open + 1..end].iter().collect();
            let token = match kind {
                'F' => Token::Field(name),
                'P' => Token::Param(name),
                'V' => Token::Variable(name),
                _ => {
                    return Err(JasperXmlError::Expression(format!(
                        "token ${kind}{{{name}}} tidak dikenal"
                    )));
                }
            };
            tokens.push(token);
            i = end + 1;
            continue;
        }
        if c == '"' || c == '\'' {
            let quote = c;
            let mut s = String::new();
            i += 1;
            let mut closed = false;
            while i < chars.len() {
                if chars[i] == '\\' && i + 1 < chars.len() {
                    s.push(chars[i + 1]);
                    i += 2;
                    continue;
                }
                if chars[i] == quote {
                    closed = true;
                    i += 1;
                    break;
                }
                s.push(chars[i]);
                i += 1;
            }
            if !closed {
                return Err(JasperXmlError::Expression("string tidak ditutup".into()));
            }
            tokens.push(Token::Str(s));
            continue;
        }
        if c.is_ascii_digit() || (c == '-' && i + 1 < chars.len() && chars[i + 1].is_ascii_digit())
        {
            let start = i;
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let raw: String = chars[start..i].iter().collect();
            let value = raw
                .parse::<f64>()
                .map_err(|_| JasperXmlError::Expression(format!("angka tidak valid: {raw}")))?;
            tokens.push(Token::Num(value));
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let ident: String = chars[start..i].iter().collect();
            tokens.push(Token::Ident(ident));
            continue;
        }
        let two: String = chars[i..(i + 2).min(chars.len())].iter().collect();
        if let Some(token) = match two.as_str() {
            "!=" => Some(Token::NotEq),
            "==" => Some(Token::Eq),
            "&&" => Some(Token::And),
            "||" => Some(Token::Or),
            _ => None,
        } {
            tokens.push(token);
            i += 2;
            continue;
        }
        let token = match c {
            '+' => Token::Plus,
            '!' => Token::Not,
            '?' => Token::Question,
            ':' => Token::Colon,
            '(' => Token::LParen,
            ')' => Token::RParen,
            '.' => Token::Dot,
            ',' => Token::Comma,
            _ => {
                return Err(JasperXmlError::Expression(format!(
                    "karakter tidak dikenal: {c}"
                )));
            }
        };
        tokens.push(token);
        i += 1;
    }
    Ok(tokens)
}

#[derive(Debug)]
enum Expr {
    Str(String),
    Num(f64),
    Null,
    Bool(bool),
    Field(String),
    Param(String),
    Variable(String),
    Not(Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Compare {
        left: Box<Expr>,
        right: Box<Expr>,
        negated: bool,
    },
    Concat(Vec<Expr>),
    Ternary {
        cond: Box<Expr>,
        yes: Box<Expr>,
        no: Box<Expr>,
    },
    EqualsCall(Box<Expr>, Box<Expr>),
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.pos).cloned();
        if token.is_some() {
            self.pos += 1;
        }
        token
    }

    fn parse_ternary(&mut self) -> Result<Expr, JasperXmlError> {
        let cond = self.parse_or()?;
        if matches!(self.peek(), Some(Token::Question)) {
            self.next();
            let yes = self.parse_ternary()?;
            if !matches!(self.next(), Some(Token::Colon)) {
                return Err(JasperXmlError::Expression("ternary tanpa ':'".into()));
            }
            let no = self.parse_ternary()?;
            return Ok(Expr::Ternary {
                cond: Box::new(cond),
                yes: Box::new(yes),
                no: Box::new(no),
            });
        }
        Ok(cond)
    }

    fn parse_or(&mut self) -> Result<Expr, JasperXmlError> {
        let mut left = self.parse_and()?;
        while matches!(self.peek(), Some(Token::Or)) {
            self.next();
            let right = self.parse_and()?;
            left = Expr::Or(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, JasperXmlError> {
        let mut left = self.parse_comparison()?;
        while matches!(self.peek(), Some(Token::And)) {
            self.next();
            let right = self.parse_comparison()?;
            left = Expr::And(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expr, JasperXmlError> {
        let left = self.parse_concat()?;
        match self.peek() {
            Some(Token::Eq) => {
                self.next();
                let right = self.parse_concat()?;
                Ok(Expr::Compare {
                    left: Box::new(left),
                    right: Box::new(right),
                    negated: false,
                })
            }
            Some(Token::NotEq) => {
                self.next();
                let right = self.parse_concat()?;
                Ok(Expr::Compare {
                    left: Box::new(left),
                    right: Box::new(right),
                    negated: true,
                })
            }
            _ => Ok(left),
        }
    }

    fn parse_concat(&mut self) -> Result<Expr, JasperXmlError> {
        let mut parts = vec![self.parse_unary()?];
        while matches!(self.peek(), Some(Token::Plus)) {
            self.next();
            parts.push(self.parse_unary()?);
        }
        if parts.len() == 1 {
            Ok(parts.remove(0))
        } else {
            Ok(Expr::Concat(parts))
        }
    }

    fn parse_unary(&mut self) -> Result<Expr, JasperXmlError> {
        if matches!(self.peek(), Some(Token::Not)) {
            self.next();
            let inner = self.parse_unary()?;
            return Ok(Expr::Not(Box::new(inner)));
        }
        self.parse_postfix()
    }

    fn parse_postfix(&mut self) -> Result<Expr, JasperXmlError> {
        let mut expr = self.parse_primary()?;
        while matches!(self.peek(), Some(Token::Dot)) {
            self.next();
            let Some(Token::Ident(name)) = self.next() else {
                return Err(JasperXmlError::Expression(
                    "nama metode tidak ditemukan".into(),
                ));
            };
            if name != "equals" {
                return Err(JasperXmlError::Expression(format!(
                    "metode tidak didukung: {name}"
                )));
            }
            if !matches!(self.next(), Some(Token::LParen)) {
                return Err(JasperXmlError::Expression("equals tanpa '('".into()));
            }
            let arg = self.parse_ternary()?;
            if !matches!(self.next(), Some(Token::RParen)) {
                return Err(JasperXmlError::Expression("equals tanpa ')'".into()));
            }
            expr = Expr::EqualsCall(Box::new(expr), Box::new(arg));
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, JasperXmlError> {
        let Some(token) = self.next() else {
            return Err(JasperXmlError::Expression("ekspresi kosong".into()));
        };
        match token {
            Token::Str(value) => Ok(Expr::Str(value)),
            Token::Num(value) => Ok(Expr::Num(value)),
            Token::Field(name) => Ok(Expr::Field(name)),
            Token::Param(name) => Ok(Expr::Param(name)),
            Token::Variable(name) => Ok(Expr::Variable(name)),
            Token::Ident(name) => match name.as_str() {
                "null" => Ok(Expr::Null),
                "true" => Ok(Expr::Bool(true)),
                "false" => Ok(Expr::Bool(false)),
                _ => Err(JasperXmlError::Expression(format!(
                    "identifier tidak dikenal: {name}"
                ))),
            },
            Token::LParen => {
                let inner = self.parse_ternary()?;
                if !matches!(self.next(), Some(Token::RParen)) {
                    return Err(JasperXmlError::Expression("kurung tidak ditutup".into()));
                }
                Ok(inner)
            }
            other => Err(JasperXmlError::Expression(format!(
                "token tidak terduga: {other:?}"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Val {
    Null,
    Bool(bool),
    Num(f64),
    Text(String),
}

impl Val {
    fn to_text(&self) -> String {
        match self {
            Val::Null => String::new(),
            Val::Bool(value) => value.to_string(),
            Val::Num(value) => format_plain(*value),
            Val::Text(value) => value.clone(),
        }
    }

    fn truthy(&self) -> bool {
        match self {
            Val::Null => false,
            Val::Bool(value) => *value,
            Val::Num(value) => *value != 0.0,
            Val::Text(value) => !value.is_empty(),
        }
    }
}

fn eval(expr: &Expr, ctx: &Context<'_>, pattern: &str) -> Val {
    match expr {
        Expr::Str(value) => Val::Text(value.clone()),
        Expr::Num(value) => Val::Num(*value),
        Expr::Null => Val::Null,
        Expr::Bool(value) => Val::Bool(*value),
        Expr::Field(name) => {
            let value = ctx.row.get(name).cloned().unwrap_or(Value::Null);
            render_value(&value, pattern)
        }
        Expr::Param(name) => {
            let value = ctx.params.get(name).cloned().unwrap_or(Value::Null);
            render_value(&value, pattern)
        }
        Expr::Variable(name) => {
            if name == "REPORT_COUNT" {
                Val::Num(ctx.row_index as f64)
            } else {
                Val::Null
            }
        }
        Expr::Not(inner) => Val::Bool(!eval(inner, ctx, "").truthy()),
        Expr::And(left, right) => {
            Val::Bool(eval(left, ctx, "").truthy() && eval(right, ctx, "").truthy())
        }
        Expr::Or(left, right) => {
            Val::Bool(eval(left, ctx, "").truthy() || eval(right, ctx, "").truthy())
        }
        Expr::Compare {
            left,
            right,
            negated,
        } => {
            let l = eval(left, ctx, "");
            let r = eval(right, ctx, "");
            let same = match (&l, &r) {
                (Val::Null, Val::Null) => true,
                (Val::Null, _) | (_, Val::Null) => false,
                (Val::Bool(a), Val::Bool(b)) => a == b,
                (Val::Num(a), Val::Num(b)) => a == b,
                _ => l.to_text() == r.to_text(),
            };
            Val::Bool(if *negated { !same } else { same })
        }
        Expr::Concat(parts) => {
            let mut out = String::new();
            for part in parts {
                out.push_str(&eval(part, ctx, "").to_text());
            }
            Val::Text(out)
        }
        Expr::Ternary { cond, yes, no } => {
            if eval(cond, ctx, "").truthy() {
                eval(yes, ctx, pattern)
            } else {
                eval(no, ctx, pattern)
            }
        }
        Expr::EqualsCall(target, arg) => {
            Val::Bool(eval(target, ctx, "").to_text() == eval(arg, ctx, "").to_text())
        }
    }
}

fn render_value(value: &Value, pattern: &str) -> Val {
    match value {
        Value::Null => Val::Null,
        Value::Bool(value) => Val::Bool(*value),
        Value::Number(number) => {
            let parsed = number.as_f64().unwrap_or(0.0);
            if pattern.contains("#,##0") {
                Val::Text(format_grouped(parsed))
            } else {
                Val::Num(parsed)
            }
        }
        Value::String(text) => {
            if pattern.contains("#,##0")
                && let Ok(number) = text.trim().parse::<f64>()
            {
                return Val::Text(format_grouped(number));
            }
            Val::Text(text.clone())
        }
        other => Val::Text(other.to_string()),
    }
}

/// Angka ribuan bergaya Indonesia memakai titik sebagai pemisah ribuan.
pub fn format_grouped(value: f64) -> String {
    if !value.is_finite() {
        return value.to_string();
    }
    if value.fract() == 0.0 && value.abs() < 9_000_000_000_000_000.0 {
        return group_integer(&format!("{}", value as i64));
    }
    let formatted = format!("{value:.2}");
    let (integer, decimal) = formatted.split_once('.').unwrap_or((&formatted, "00"));
    format!("{}.{}", group_integer(integer), decimal)
}

fn format_plain(value: f64) -> String {
    if !value.is_finite() {
        return value.to_string();
    }
    if value.fract() == 0.0 && value.abs() < 9_000_000_000_000_000.0 {
        return format!("{}", value as i64);
    }
    let mut s = format!("{value}");
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    s
}

fn group_integer(raw: &str) -> String {
    let (sign, digits) = match raw.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", raw),
    };
    if digits.len() <= 3 {
        return format!("{sign}{digits}");
    }
    let mut out = String::new();
    let len = digits.len();
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (len - idx) % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    format!("{sign}{out}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn row() -> ReportRow {
        let mut map = ReportRow::new();
        map.insert("nama".into(), json!("Barang A"));
        map.insert("harga".into(), json!(10000));
        map.insert("email".into(), Value::Null);
        map.insert("telp".into(), json!("0812"));
        map
    }

    fn params() -> ReportParams {
        let mut map = ReportParams::new();
        map.insert("COMPANY_NAME".into(), json!("PT Contoh"));
        map
    }

    #[test]
    fn concatenation_and_fields() {
        let out = evaluate("\"Telp: \" + $F{telp}", &row(), &params(), 1, "").expect("valid");
        assert_eq!(out, "Telp: 0812");
    }

    #[test]
    fn ternary_and_equals() {
        let expr = "$F{email} != null ? $F{email} : \"-\"";
        assert_eq!(
            evaluate(expr, &row(), &params(), 1, "").expect("valid"),
            "-"
        );
        let expr = "$F{email} != null && !$F{email}.equals(\"\") ? $F{email} : \"-\"";
        assert_eq!(
            evaluate(expr, &row(), &params(), 1, "").expect("valid"),
            "-"
        );
    }

    #[test]
    fn formatting_and_params_and_count() {
        assert_eq!(
            evaluate("$F{harga}", &row(), &params(), 1, "#,##0").expect("valid"),
            "10.000"
        );
        assert_eq!(
            evaluate("$P{COMPANY_NAME}", &row(), &params(), 1, "").expect("valid"),
            "PT Contoh"
        );
        assert_eq!(
            evaluate("$V{REPORT_COUNT}", &row(), &params(), 3, "").expect("valid"),
            "3"
        );
        assert_eq!(format_grouped(1_250_000.0), "1.250.000");
    }
}
