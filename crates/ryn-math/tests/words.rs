//! Every English word of the crate comes from one table, `src/words.rs`, so that the
//! words can move into a Fluent file (`docs/engine/maths.md`, "The table of words").

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use ryn_math::Word;

/// The files of `src/` that can hold text with letters: the table of words, and the names
/// of the MathML markup and of the notation that the parser reads (not words to speak).
const TEXT_FILES: [&str; 2] = ["words.rs", "names.rs"];

/// The string literals of Rust source, without comments and character literals.
fn string_literals(source: &str) -> Vec<String> {
    let bytes = source.as_bytes();
    let mut out = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'/' if bytes.get(at + 1) == Some(&b'/') => {
                while at < bytes.len() && bytes[at] != b'\n' {
                    at += 1;
                }
            }
            b'/' if bytes.get(at + 1) == Some(&b'*') => {
                at += 2;
                while at + 1 < bytes.len() && !(bytes[at] == b'*' && bytes[at + 1] == b'/') {
                    at += 1;
                }
                at += 2;
            }
            b'\'' => {
                // A character literal ('a', '\n', '\u{2062}') or a lifetime ('a).
                let rest = &source[at + 1..];
                let end = if rest.starts_with('\\') {
                    rest.find('\'').map(|i| i + 1)
                } else {
                    let c = rest.chars().next().map_or(0, char::len_utf8);
                    (rest[c..].starts_with('\'')).then_some(c + 1)
                };
                at += end.map_or(1, |end| end + 1);
            }
            b'"' => {
                let start = at + 1;
                at = start;
                while at < bytes.len() && bytes[at] != b'"' {
                    at += if bytes[at] == b'\\' { 2 } else { 1 };
                }
                out.push(source[start..at.min(bytes.len())].to_owned());
                at += 1;
            }
            _ => at += 1,
        }
    }
    out
}

/// Whether a literal has a letter outside its escapes (`\n`, `\u{2212}`).
fn has_letter(literal: &str) -> bool {
    let mut chars = literal.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if chars.next() == Some('u') {
                    for c in chars.by_ref() {
                        if c == '}' {
                            break;
                        }
                    }
                }
            }
            c if c.is_alphabetic() => return true,
            _ => {}
        }
    }
    false
}

#[test]
fn only_the_table_of_words_holds_english_words() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut checked = 0;
    for entry in fs::read_dir(&src).expect("src") {
        let path = entry.expect("an entry").path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_owned();
        if TEXT_FILES.contains(&name.as_str()) || name.ends_with("_tests.rs") {
            continue;
        }
        let source = fs::read_to_string(&path).expect("a source file");
        for literal in string_literals(&source) {
            assert!(
                !has_letter(&literal),
                "{name}: the text {literal:?} belongs in src/words.rs"
            );
        }
        checked += 1;
    }
    assert!(checked >= 4, "the test read {checked} files");
}

#[test]
fn the_scan_finds_a_word_in_a_literal_and_skips_comments_and_characters() {
    let literals = string_literals(
        "// \"skip\"\nlet a = 'x'; let b = \"plus\"; /* \"no\" */ 'l: {} \"\\\"q\"",
    );
    assert_eq!(literals, ["plus", "\\\"q"]);
    assert!(has_letter("plus"));
    assert!(!has_letter("\\u{2212}\\n, "));
    assert!(has_letter("\\u{2212}x"));
}

#[test]
fn each_word_has_a_fluent_id_and_a_message_in_english() {
    let mut ids = HashSet::new();
    for word in Word::ALL {
        let id = word.id();
        assert!(id.starts_with("math-"), "{id}");
        assert!(
            id.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
            "{id}"
        );
        assert!(ids.insert(id), "{id} twice");
        assert!(
            ryn_text::texts().has(id),
            "{id} is not in locales/en/math.ftl"
        );
        let values: Vec<(&str, &str)> = word.variables().iter().map(|v| (*v, "7")).collect();
        let text = word.fill(&values);
        assert_ne!(
            text,
            id,
            "{id} needs other variables than {:?}",
            word.variables()
        );
        assert!(!text.trim().is_empty(), "{id}");
        assert_eq!(text.trim(), text, "{id}");
        if word.variables().is_empty() {
            assert_eq!(word.text(), text, "{id}");
        }
    }
}

#[test]
fn a_word_with_variables_takes_their_values() {
    use ryn_math::words::{COLUMNS, LETTER, ROWS};
    assert_eq!(Word::Over.text(), "over");
    assert_eq!(
        Word::Matrix.fill(&[(ROWS, "2"), (COLUMNS, "3")]),
        "the 2 by 3 matrix"
    );
    assert_eq!(Word::Capital.fill(&[(LETTER, "A")]), "capital A");
}

#[test]
fn the_fluent_file_has_only_the_words_of_the_table() {
    let (_, ftl) = ryn_text::files("en")
        .iter()
        .find(|(name, _)| *name == "math.ftl")
        .expect("locales/en/math.ftl");
    let messages = ftl.lines().filter(|l| l.starts_with("math-")).count();
    assert_eq!(messages, Word::ALL.len());
}
