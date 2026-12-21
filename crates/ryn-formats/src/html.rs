//! Converts HTML and XHTML to plain text.

use crate::markup::{Token, Tokenizer, local_name};

/// Returns the visible text of an HTML or XHTML document. Skips `<head>`, `<script>`,
/// and `<style>`. Block elements start a new line. Runs of ASCII whitespace become one
/// space. Other characters, for example a no-break space, stay unchanged.
pub fn html_to_text(src: &str) -> String {
    let mut raw = String::with_capacity(src.len() / 2);
    let mut in_head = false;
    for token in Tokenizer::new(src) {
        match token {
            Token::Start {
                name, self_closing, ..
            } => {
                let name = local_name(name);
                match name.as_str() {
                    "head" if !self_closing => in_head = true,
                    "body" => in_head = false,
                    _ => {}
                }
                if is_block(&name) {
                    raw.push('\n');
                }
            }
            Token::End { name } => {
                let name = local_name(name);
                if name == "head" {
                    in_head = false;
                }
                if is_block(&name) {
                    raw.push('\n');
                }
            }
            Token::Text(text) if !in_head => {
                raw.extend(text.chars().map(|c| match c {
                    '\n' | '\r' | '\t' | '\x0C' => ' ',
                    c => c,
                }));
            }
            Token::Text(_) | Token::Raw(_) => {}
        }
    }
    let mut out = String::with_capacity(raw.len());
    for line in raw.split('\n') {
        let mut words = line.split(' ').filter(|w| !w.is_empty()).peekable();
        if words.peek().is_none() {
            continue;
        }
        if !out.is_empty() {
            out.push('\n');
        }
        for (i, word) in words.enumerate() {
            if i > 0 {
                out.push(' ');
            }
            out.push_str(word);
        }
    }
    out
}

fn is_block(name: &str) -> bool {
    matches!(
        name,
        "address"
            | "article"
            | "aside"
            | "blockquote"
            | "body"
            | "br"
            | "caption"
            | "dd"
            | "div"
            | "dl"
            | "dt"
            | "figcaption"
            | "figure"
            | "footer"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "header"
            | "hr"
            | "html"
            | "li"
            | "main"
            | "nav"
            | "ol"
            | "p"
            | "pagebreak"
            | "pre"
            | "section"
            | "table"
            | "tbody"
            | "td"
            | "tfoot"
            | "th"
            | "thead"
            | "tr"
            | "ul"
    )
}

#[cfg(test)]
#[path = "html_tests.rs"]
mod tests;
