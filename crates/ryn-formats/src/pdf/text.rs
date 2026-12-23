use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::cmap::CMap;
use super::content::{MAX_DOCUMENT_CONTENT, MAX_DOCUMENT_FORM_RUNS, MAX_FORM_BYTES, MAX_PAGE_TEXT};
use super::document::Document;
use super::encoding::{glyph_text, macroman_char, winansi_char};
use super::font::MAX_DIFFERENCES;
use super::object::{Dict, Lexer, Object, Stream, Token};

/// The nesting of form XObjects, which run by recursion. The text of a deeper form is left out.
const MAX_FORM_DEPTH: usize = 8;
/// The form XObjects that run for one page. The text of a later form is left out.
const MAX_FORM_RUNS: usize = 1000;
/// In thousandths of a text unit.
const TJ_WORD_GAP: f64 = -200.0;

#[cfg(test)]
pub fn page_text(doc: &Document, content: &[u8], resources: Option<&Dict>) -> String {
    page_text_in(doc, content, resources, &mut DocumentFonts::default())
}

/// The keys are addresses in the document, so one value serves one document only.
#[derive(Default)]
pub(super) struct DocumentFonts {
    fonts: HashMap<FontKey, Rc<Font>>,
    cmaps: HashMap<*const Stream, Option<Rc<CMap>>>,
    decoded: u64,
    blank: Rc<Font>,
    form_runs: usize,
}

impl DocumentFonts {
    pub(super) fn content_spent(&self) -> bool {
        self.decoded >= MAX_DOCUMENT_CONTENT
    }

    pub(super) fn run_content(&mut self, bytes: usize) {
        let bytes = u64::try_from(bytes).unwrap_or(u64::MAX);
        self.decoded = self.decoded.saturating_add(bytes);
    }
}

pub(super) fn page_text_in(
    doc: &Document,
    content: &[u8],
    resources: Option<&Dict>,
    fonts: &mut DocumentFonts,
) -> String {
    let mut extractor = Extractor {
        doc,
        out: String::new(),
        fonts: std::mem::take(fonts),
        form_stack: Vec::new(),
        form_runs: 0,
        form_bytes: 0,
        failed_forms: HashSet::new(),
    };
    extractor.run(content, resources, 0);
    let Extractor {
        out, fonts: kept, ..
    } = extractor;
    *fonts = kept;
    out
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum FontKey {
    Id(u32),
    Direct(usize),
}

struct Extractor<'d> {
    doc: &'d Document,
    out: String,
    fonts: DocumentFonts,
    form_stack: Vec<&'d Stream>,
    form_runs: usize,
    form_bytes: usize,
    failed_forms: HashSet<*const Stream>,
}

impl<'d> Extractor<'d> {
    fn room(&self) -> usize {
        MAX_PAGE_TEXT.saturating_sub(self.out.len())
    }

    fn push(&mut self, text: &str) {
        for c in text.chars().filter(|c| !c.is_control() || *c == '\n') {
            if self.out.len() + c.len_utf8() > MAX_PAGE_TEXT {
                break;
            }
            self.out.push(c);
        }
    }

    fn space(&mut self) {
        if !self.out.is_empty() && !self.out.ends_with(char::is_whitespace) && self.room() > 0 {
            self.out.push(' ');
        }
    }

    fn newline(&mut self) {
        if !self.out.ends_with('\n') && self.room() > 0 {
            self.out.push('\n');
        }
    }

    fn resource(
        &self,
        resources: Option<&'d Dict>,
        category: &[u8],
        name: &[u8],
    ) -> Option<&'d Object> {
        let category = self.doc.get(resources?, category)?.as_dict()?;
        self.doc.entry(category, name)
    }

    fn font(&mut self, resources: Option<&'d Dict>, name: &[u8]) -> Rc<Font> {
        let Some(reference) = self.resource(resources, b"Font", name) else {
            return self.fonts.blank.clone();
        };
        let key = match reference {
            Object::Ref(id, _) => FontKey::Id(*id),
            direct => FontKey::Direct(std::ptr::from_ref(direct) as usize),
        };
        if let Some(font) = self.fonts.fonts.get(&key) {
            return font.clone();
        }
        let doc = self.doc;
        let font = Rc::new(
            doc.resolve(reference)
                .as_dict()
                .map(|dict| Font::load(doc, dict, &mut self.fonts.cmaps))
                .unwrap_or_default(),
        );
        self.fonts.fonts.insert(key, font.clone());
        font
    }

    fn run(&mut self, content: &[u8], resources: Option<&'d Dict>, depth: usize) {
        let mut lexer = Lexer::new(content, 0);
        let mut operands: Vec<Object> = Vec::new();
        let mut font = self.fonts.blank.clone();
        let mut line_y: Option<f64> = None;
        while let Some(token) = lexer.next_token() {
            let Ok(token) = token else {
                break;
            };
            let operator = match token {
                Token::Keyword(op) => op,
                Token::Int(i) => {
                    operands.push(Object::Int(i));
                    continue;
                }
                other => {
                    match lexer.object_from(other, 1) {
                        Ok(object) => operands.push(object),
                        Err(_) => operands.clear(),
                    }
                    if operands.len() > 4096 {
                        operands.clear();
                    }
                    continue;
                }
            };
            let number = |i: usize| operands.get(i).and_then(Object::as_f64);
            match operator {
                b"BT" => self.space(),
                b"Tf" => {
                    if let Some(name) = operands.first().and_then(Object::as_name) {
                        font = self.font(resources, name);
                    }
                }
                b"Tj" => {
                    if let Some(bytes) = operands.last().and_then(Object::as_bytes) {
                        self.push(&font.decode(bytes, self.room()));
                    }
                }
                b"'" | b"\"" => {
                    self.newline();
                    if let Some(bytes) = operands.last().and_then(Object::as_bytes) {
                        self.push(&font.decode(bytes, self.room()));
                    }
                }
                b"TJ" => {
                    for item in operands
                        .last()
                        .and_then(Object::as_array)
                        .unwrap_or_default()
                    {
                        match item {
                            Object::String(bytes) => {
                                let text = font.decode(bytes, self.room());
                                self.push(&text);
                            }
                            other => {
                                if other.as_f64().is_some_and(|n| n <= TJ_WORD_GAP) {
                                    self.space();
                                }
                            }
                        }
                    }
                }
                b"T*" => self.newline(),
                b"Td" | b"TD" => {
                    if number(1).is_some_and(|ty| ty != 0.0) {
                        self.newline();
                    } else {
                        self.space();
                    }
                }
                b"Tm" => {
                    let y = number(5);
                    match (line_y, y) {
                        (Some(previous), Some(y)) if (previous - y).abs() > 0.01 => {
                            self.newline();
                        }
                        _ => self.space(),
                    }
                    line_y = y;
                }
                b"Do" if depth < MAX_FORM_DEPTH => {
                    let form = operands
                        .first()
                        .and_then(Object::as_name)
                        .and_then(|name| self.resource(resources, b"XObject", name))
                        .map(|o| self.doc.resolve(o));
                    if let Some(Object::Stream(stream)) = form
                        && stream.dict.get(b"Subtype").and_then(Object::as_name) == Some(b"Form")
                        && !self.form_stack.iter().any(|s| std::ptr::eq(*s, stream))
                        && self.form_runs < MAX_FORM_RUNS
                        && self.fonts.form_runs < MAX_DOCUMENT_FORM_RUNS
                        && self.form_bytes < MAX_FORM_BYTES
                        && !self.fonts.content_spent()
                        && self.room() > 0
                        && !self.failed_forms.contains(&std::ptr::from_ref(stream))
                    {
                        let Ok(data) = self.doc.decode_stream(stream) else {
                            self.failed_forms.insert(std::ptr::from_ref(stream));
                            operands.clear();
                            continue;
                        };
                        self.form_bytes = self.form_bytes.saturating_add(data.len());
                        self.fonts.run_content(data.len());
                        let form_resources = self
                            .doc
                            .get(&stream.dict, b"Resources")
                            .and_then(Object::as_dict)
                            .or(resources);
                        self.form_runs += 1;
                        self.fonts.form_runs += 1;
                        self.form_stack.push(stream);
                        self.space();
                        self.run(&data, form_resources, depth + 1);
                        self.space();
                        self.form_stack.pop();
                    }
                }
                b"ID" => skip_inline_image(&mut lexer),
                _ => {}
            }
            operands.clear();
        }
    }
}

fn skip_inline_image(lexer: &mut Lexer<'_>) {
    let data = lexer.data;
    let mut i = lexer.pos + 1;
    while i + 2 <= data.len() {
        if &data[i..i + 2] == b"EI"
            && super::object::is_whitespace(data[i - 1])
            && data
                .get(i + 2)
                .is_none_or(|&b| !super::object::is_regular(b))
        {
            lexer.pos = i + 2;
            return;
        }
        i += 1;
    }
    lexer.pos = data.len();
}

struct Font {
    composite: bool,
    to_unicode: Option<Rc<CMap>>,
    encoding: Vec<String>,
}

impl Default for Font {
    fn default() -> Font {
        Font {
            composite: false,
            to_unicode: None,
            encoding: (0..=255u8).map(|b| simple_char(winansi_char(b))).collect(),
        }
    }
}

fn simple_char(c: char) -> String {
    if c.is_control() {
        String::new()
    } else {
        c.to_string()
    }
}

impl Font {
    fn load(
        doc: &Document,
        dict: &Dict,
        cmaps: &mut HashMap<*const Stream, Option<Rc<CMap>>>,
    ) -> Font {
        let mut font = Font {
            composite: dict.get(b"Subtype").and_then(Object::as_name) == Some(b"Type0"),
            ..Font::default()
        };
        if let Some(Object::Stream(stream)) = doc.get(dict, b"ToUnicode") {
            font.to_unicode = cmaps
                .entry(std::ptr::from_ref(stream))
                .or_insert_with(|| {
                    doc.decode_stream(stream)
                        .ok()
                        .map(|data| Rc::new(CMap::parse(&data)))
                })
                .clone();
        }
        if font.composite {
            return font;
        }
        let (base, differences) = match doc.get(dict, b"Encoding") {
            Some(Object::Name(name)) => (Some(name.as_slice()), None),
            Some(Object::Dict(encoding)) => (
                doc.get(encoding, b"BaseEncoding").and_then(Object::as_name),
                doc.get(encoding, b"Differences").and_then(Object::as_array),
            ),
            _ => (None, None),
        };
        if base == Some(b"MacRomanEncoding") {
            font.encoding = (0..=255u8).map(|b| simple_char(macroman_char(b))).collect();
        }
        let mut code: Option<usize> = None;
        for item in differences.unwrap_or_default().iter().take(MAX_DIFFERENCES) {
            match doc.resolve(item) {
                Object::Int(n) => code = usize::try_from(*n).ok(),
                Object::Name(name) => {
                    if let Some(c) = code.filter(|&c| c < 256) {
                        font.encoding[c] = glyph_text(name).unwrap_or_default();
                    }
                    code = code.map(|c| c + 1);
                }
                _ => {}
            }
        }
        font
    }

    fn decode(&self, bytes: &[u8], limit: usize) -> String {
        let mut out = String::new();
        if self.composite {
            let Some(cmap) = &self.to_unicode else {
                return out;
            };
            let mut i = 0;
            while i < bytes.len() && out.len() < limit {
                // A CMap can give a code of no bytes. Take at least one, so that the loop moves
                // forward.
                let len = cmap.code_length(&bytes[i..]).unwrap_or(2).max(1);
                let Some(code) = bytes.get(i..i + len) else {
                    break;
                };
                if let Some(text) = cmap.lookup(code) {
                    out.push_str(&text);
                }
                i += len;
            }
            return out;
        }
        for &b in bytes {
            if out.len() >= limit {
                break;
            }
            match self.to_unicode.as_ref().and_then(|m| m.lookup(&[b])) {
                Some(text) => out.push_str(&text),
                None => out.push_str(&self.encoding[usize::from(b)]),
            }
        }
        out
    }
}

#[cfg(test)]
#[path = "text_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "text_repeated_forms_tests.rs"]
mod text_repeated_forms_tests;
