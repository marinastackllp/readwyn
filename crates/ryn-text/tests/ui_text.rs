//! The text of the UI is in `locales/`, not in the code (`docs/ui/text.md`).
//!
//! - Each string literal of the scanned crates that is UI text is in a file of the list
//!   `tests/text_in_code.txt`, and the count of the file is the count of the list. The list
//!   shrinks until it is empty.
//! - Each message that the code uses with `text!` is in `locales/en/`, with the arguments
//!   that the message needs. Each message of `locales/en/` is used.
//! - Each translation has only messages that `locales/en/` has.
//!
//! The tests read the source tree of the run (`ryn_test_rules::tree`). A test machine
//! without the source tree (a Linux VM, `docs/platforms/linux.md`) skips them.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use fluent_syntax::ast;

/// The source folders of the crates whose strings the UI shows or speaks:
///
/// - The UI and the view.
/// - The backends of `Backend` and the protocol: a toast or a sheet shows the message of an
///   `ApiError`, and the catalogue of `ryn-server` for reader apps is text that a reader app
///   shows.
/// - The crates whose errors and names reach a toast, a sheet, a report, or Settings
///   (`ryn-core` and its crates `ryn-host`, `ryn-listening`, `ryn-match`, `ryn-platform`,
///   `ryn-assets`, and `ryn-secrets` among them).
/// - `ryn-text` itself: the separator of a list (`ryn_text::join_list`). Its tests give the
///   functions of `text!` an id that `locales/en/` does not have, not the macro.
///
/// The scan does not read these crates, because their text never reaches the UI:
///
/// - `ryn-fixtures` makes the sample books and the files of the tests.
/// - `ryn-render3d`, `ryn-render3d-demo`, and `ryn-scene3d` draw the 3D library and build
///   its assets. Their literals are names of fonts, labels of the GPU, and names of parts.
/// - `ryn-pdf-eval` and `ryn-headless` are command-line programs: a tool for developers,
///   and the `ryn-server` command of a Linux server for its administrator.
/// - `ryn-cli` and `ryn-cli-launcher` are the command-line program `readwyn-cli`
///   (`docs/engine/cli.md`). Its help and its JSON keys stay in English, so that an agent
///   and a script read the same words in every language. The error messages that it passes
///   on from `Backend` come from the scanned crates.
/// - `ryn-parse` reads bytes. Its errors are parse errors for developers, and it depends on
///   no crate (`docs/architecture.md`, "One home for each helper").
///
/// If the UI shows a text of another crate, add the folder of that crate here.
const SCANNED: [&str; 46] = [
    "crates/ryn-api/src",
    "crates/ryn-add/src",
    "crates/ryn-ui/src",
    "crates/ryn-view/src",
    "crates/ryn-library3d/src",
    "crates/ryn-app/src",
    "crates/ryn-math/src",
    "crates/ryn-client/src",
    "crates/ryn-server/src",
    "crates/ryn-protocol/src",
    "crates/ryn-core/src",
    "crates/ryn-host/src",
    "crates/ryn-listening/src",
    "crates/ryn-secrets/src",
    "crates/ryn-assets/src",
    "crates/ryn-platform/src",
    "crates/ryn-device-sync/src",
    "crates/ryn-match/src",
    "crates/ryn-health/src",
    "crates/ryn-reading/src",
    "crates/ryn-stats/src",
    "crates/ryn-sync-services/src",
    "crates/ryn-words/src",
    "crates/ryn-library-list/src",
    "crates/ryn-omnibus/src",
    "crates/ryn-details/src",
    "crates/ryn-covers/src",
    "crates/ryn-spines/src",
    "crates/ryn-importer/src",
    "crates/ryn-device/src",
    "crates/ryn-sync/src",
    "crates/ryn-metadata/src",
    "crates/ryn-reader/src",
    "crates/ryn-http/src",
    "crates/ryn-search/src",
    "crates/ryn-kobo/src",
    "crates/ryn-kindle/src",
    "crates/ryn-dict/src",
    "crates/ryn-quicklook/src",
    "crates/ryn-store/src",
    "crates/ryn-tts/src",
    "crates/ryn-speech/src",
    "crates/ryn-formats/src",
    "crates/ryn-convert/src",
    "crates/ryn-mtp/src",
    "crates/ryn-text/src",
];

/// The source folders of the tools that write messages of `locales/` into the packages of
/// the app, in each language (the crate docs of `tools/language-declarations`). They name
/// each message by its id, as a string literal, not with `text!`: the scan reads only those
/// ids, for the check that each English message is used.
const DECLARING: [&str; 1] = ["tools/language-declarations/src"];

/// The list of the files that still have UI text, each with its count.
const LIST: &str = include_str!("text_in_code.txt");

/// The calls and macros whose string literals are text for developers, not UI text. The
/// name is the last segment of the path, with `!` for a macro, or the whole path.
const DEVELOPER_TEXT: [&str; 34] = [
    "panic!",
    "unreachable!",
    "todo!",
    "unimplemented!",
    "assert!",
    "assert_eq!",
    "assert_ne!",
    "debug_assert!",
    "debug_assert_eq!",
    "debug_assert_ne!",
    "eprintln!",
    "eprint!",
    // The log of the app (`docs/build-and-test.md`, "The log of the app"): the words of the
    // system for a report, never for the user (`docs/ui/text.md`, "Messages of failure").
    "error!",
    "warn!",
    "info!",
    "debug!",
    "trace!",
    "println!",
    "print!",
    "include_str!",
    "include_bytes!",
    "env!",
    "option_env!",
    "concat!",
    "cfg!",
    "stringify!",
    "actions!",
    "expect",
    "expect_err",
    "debug_selector",
    "key_context",
    "binding",
    "KeyBinding::new",
    "#",
];

/// The text of a line comment that marks the literals of its line, and of the next line,
/// as not UI text. Write the reason after it. A literal that the code reads, writes, or
/// compares, and that the UI never shows, takes it: a key, a file format, a name of a font,
/// a service, or a maker, an error for developers. A key context ("Reader", "Colours",
/// "Reader listening") and the name of a font family ("Menlo", "DejaVu Sans Mono") look like
/// UI text to the scan, and take it too.
const MARKER: &str = "not ui text";

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Ident(String),
    Punct(char),
    /// A string literal: its text as in the source, and true for a byte or C string.
    Str(String, bool),
    Comment(String),
    Other,
}

/// The tokens of Rust `source`, each with its line (from 1).
fn tokens(source: &str) -> Vec<(Token, usize)> {
    let chars: Vec<char> = source.chars().collect();
    let mut out = Vec::new();
    let mut line = 1;
    let mut i = 0;
    let at = |i: usize| chars.get(i).copied();
    while i < chars.len() {
        let c = chars[i];
        let start_line = line;
        if c == '\n' {
            line += 1;
            i += 1;
        } else if c.is_whitespace() {
            i += 1;
        } else if c == '/' && at(i + 1) == Some('/') {
            let end = (i..chars.len())
                .find(|j| chars[*j] == '\n')
                .unwrap_or(chars.len());
            out.push((Token::Comment(chars[i..end].iter().collect()), start_line));
            i = end;
        } else if c == '/' && at(i + 1) == Some('*') {
            let mut depth = 0;
            while i < chars.len() {
                if chars[i] == '/' && at(i + 1) == Some('*') {
                    depth += 1;
                    i += 2;
                } else if chars[i] == '*' && at(i + 1) == Some('/') {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    if chars[i] == '\n' {
                        line += 1;
                    }
                    i += 1;
                }
            }
        } else if c == '"' {
            let (text, end) = quoted(&chars, i + 1, 0, true);
            line += text.matches('\n').count();
            out.push((Token::Str(text, false), start_line));
            i = end;
        } else if c == '\'' {
            // A character literal, or a lifetime.
            if at(i + 1) == Some('\\') {
                i = (i + 3..chars.len())
                    .find(|j| chars[*j] == '\'')
                    .map_or(chars.len(), |j| j + 1);
                out.push((Token::Other, start_line));
            } else if at(i + 2) == Some('\'') {
                i += 3;
                out.push((Token::Other, start_line));
            } else {
                i += 1;
            }
        } else if c.is_alphabetic() || c == '_' {
            let end = (i..chars.len())
                .find(|j| !(chars[*j].is_alphanumeric() || chars[*j] == '_'))
                .unwrap_or(chars.len());
            let word: String = chars[i..end].iter().collect();
            let raw = matches!(word.as_str(), "r" | "br" | "cr");
            let prefixed = matches!(word.as_str(), "b" | "c");
            if raw && matches!(at(end), Some('"' | '#')) {
                let hashes = chars[end..].iter().take_while(|c| **c == '#').count();
                let (text, after) = quoted(&chars, end + hashes + 1, hashes, false);
                line += text.matches('\n').count();
                out.push((Token::Str(text, word != "r"), start_line));
                i = after;
            } else if prefixed && at(end) == Some('"') {
                let (text, after) = quoted(&chars, end + 1, 0, true);
                line += text.matches('\n').count();
                out.push((Token::Str(text, true), start_line));
                i = after;
            } else {
                out.push((Token::Ident(word), start_line));
                i = end;
            }
        } else if c.is_ascii_digit() {
            i = (i..chars.len())
                .find(|j| !(chars[*j].is_alphanumeric() || chars[*j] == '_'))
                .unwrap_or(chars.len());
            out.push((Token::Other, start_line));
        } else {
            out.push((Token::Punct(c), start_line));
            i += 1;
        }
    }
    out
}

/// The text of a string literal that starts at `from`, after its opening quote, and the
/// index after its end.
fn quoted(chars: &[char], from: usize, hashes: usize, escapes: bool) -> (String, usize) {
    let mut i = from;
    while i < chars.len() {
        if escapes && chars[i] == '\\' {
            i += 2;
            continue;
        }
        let closed = chars
            .get(i + 1..i + 1 + hashes)
            .is_some_and(|h| h.iter().all(|c| *c == '#'));
        if chars[i] == '"' && closed {
            return (chars[from..i].iter().collect(), i + 1 + hashes);
        }
        i += 1;
    }
    (chars[from..].iter().collect(), chars.len())
}

/// A string literal of the code.
#[derive(Debug)]
struct Literal {
    line: usize,
    text: String,
    /// True if the literal is text for developers, test code, an attribute, or the id of a
    /// message.
    excluded: bool,
}

/// A use of the macro `text!`.
#[derive(Debug)]
struct Use {
    line: usize,
    id: String,
    arguments: BTreeSet<String>,
    /// The arguments whose value is the text of an error (`error_text`).
    error_texts: Vec<String>,
    /// True in test code.
    test: bool,
}

struct Frame {
    name: String,
    test: bool,
    /// The index of the current argument of a call.
    argument: usize,
    /// For `text!`: the id and the argument names.
    id: Option<String>,
    names: BTreeSet<String>,
    /// True if the bracket opens on a line that a marker comment marks: each literal inside
    /// is not UI text.
    marked: bool,
    line: usize,
    /// The index of the token that opens the bracket.
    start: usize,
}

/// The index of the argument that holds the id of a message, if the macro `name` gives a
/// text: the first of `text!`, the second of `text_in!` (after the language).
fn id_argument(name: &str) -> Option<usize> {
    match name.rsplit("::").next() {
        Some("text!") => Some(0),
        Some("text_in!") => Some(1),
        _ => None,
    }
}

/// The string literals and the uses of `text!` and `text_in!` of Rust `source`.
fn scan(source: &str) -> (Vec<Literal>, Vec<Use>) {
    let tokens = tokens(source);
    let mut literals = Vec::new();
    let mut uses = Vec::new();
    // The lines of a marker comment and the lines after them. A marker after a literal on
    // its line marks the literal too, so the lines are known before the scan.
    let marked: BTreeSet<usize> = tokens
        .iter()
        .filter(|(token, _)| {
            matches!(token, Token::Comment(text) if text.to_lowercase().contains(MARKER))
        })
        .flat_map(|(_, line)| [*line, *line + 1])
        .collect();
    let mut stack: Vec<Frame> = Vec::new();
    // `#[cfg(test)]` was read, and the next block is test code.
    let mut pending_test = false;
    let ident = |k: usize| match tokens.get(k) {
        Some((Token::Ident(name), _)) => Some(name.as_str()),
        _ => None,
    };
    let punct = |k: usize| match tokens.get(k) {
        Some((Token::Punct(c), _)) => Some(*c),
        _ => None,
    };
    // The path that ends at token `end`: `a::b::c`, and `c!` for a macro.
    let path_before = |end: usize| -> String {
        let mut k = end;
        let mut name = String::new();
        if punct(k) == Some('!') {
            name.push('!');
            if k == 0 {
                return String::new();
            }
            k -= 1;
        }
        let Some(last) = ident(k) else {
            return String::new();
        };
        name.insert_str(0, last);
        while k >= 3 && punct(k - 1) == Some(':') && punct(k - 2) == Some(':') {
            match ident(k - 3) {
                Some(segment) => {
                    name.insert_str(0, &format!("{segment}::"));
                    k -= 3;
                }
                None => break,
            }
        }
        name
    };
    for (k, (token, line)) in tokens.iter().enumerate() {
        let in_test = stack.iter().any(|f| f.test);
        match token {
            Token::Punct('#') => {
                // `#[cfg(test)]` or `#[cfg(any(test, ...))]`.
                let mut j = k + 1;
                if punct(j) == Some('!') {
                    j += 1;
                }
                if punct(j) == Some('[') && ident(j + 1) == Some("cfg") {
                    let mut depth = 0;
                    let mut words = Vec::new();
                    for (t, _) in &tokens[j..] {
                        match t {
                            Token::Punct('[') => depth += 1,
                            Token::Punct(']') => {
                                depth -= 1;
                                if depth == 0 {
                                    break;
                                }
                            }
                            Token::Ident(w) => words.push(w.as_str()),
                            _ => {}
                        }
                    }
                    if words.contains(&"test") && !words.contains(&"not") {
                        pending_test = true;
                    }
                }
            }
            Token::Punct(open @ ('(' | '[' | '{')) => {
                // An attribute: `#[...]` or `#![...]`.
                let attribute = *open == '['
                    && k > 0
                    && (punct(k - 1) == Some('#')
                        || (k > 1 && punct(k - 1) == Some('!') && punct(k - 2) == Some('#')));
                let name = if attribute {
                    "#".to_owned()
                } else if k > 0 {
                    path_before(k - 1)
                } else {
                    String::new()
                };
                let test = *open == '{' && pending_test;
                if test {
                    pending_test = false;
                }
                stack.push(Frame {
                    name,
                    test,
                    argument: 0,
                    id: None,
                    names: BTreeSet::new(),
                    marked: marked.contains(line),
                    line: *line,
                    start: k,
                });
            }
            Token::Punct(')' | ']' | '}') => {
                if let Some(frame) = stack.pop()
                    && id_argument(&frame.name).is_some()
                    && let Some(id) = frame.id
                {
                    uses.push(Use {
                        line: frame.line,
                        id,
                        arguments: frame.names,
                        error_texts: error_texts(&tokens[frame.start..k]),
                        test: in_test,
                    });
                }
            }
            Token::Punct(',') => {
                if let Some(frame) = stack.last_mut() {
                    frame.argument += 1;
                }
            }
            Token::Punct(';') => {
                if pending_test && stack.last().is_none_or(|f| f.name.is_empty()) {
                    pending_test = false;
                }
            }
            Token::Punct('=') => {
                // An argument `name = value` of `text!`.
                if let Some(frame) = stack.last_mut()
                    && id_argument(&frame.name).is_some_and(|at| frame.argument > at)
                    && punct(k + 1) != Some('=')
                    && let Some(name) = k.checked_sub(1).and_then(ident)
                {
                    frame.names.insert(name.to_owned());
                }
            }
            Token::Str(text, byte) => {
                let developer = stack.iter().any(|f| {
                    let last = f.name.rsplit("::").next().unwrap_or("");
                    DEVELOPER_TEXT.contains(&last) || DEVELOPER_TEXT.contains(&f.name.as_str())
                });
                let mut id = false;
                if let Some(frame) = stack.last_mut()
                    && id_argument(&frame.name) == Some(frame.argument)
                {
                    frame.id = Some(text.clone());
                    id = true;
                }
                literals.push(Literal {
                    line: *line,
                    text: text.clone(),
                    excluded: *byte
                        || developer
                        || in_test
                        || id
                        || marked.contains(line)
                        || stack.iter().any(|f| f.marked),
                });
            }
            _ => {}
        }
    }
    (literals, uses)
}

/// The names of the variables that hold an error, in the code of the scanned crates.
const ERROR_NAMES: [&str; 6] = ["e", "err", "error", "io_error", "source", "cause"];

/// The arguments of the call `tokens` (from its opening bracket) whose value is the text of
/// an error: `to_string()` of a variable of `ERROR_NAMES`, or a `format!` that writes one.
/// The words of the system go to the log, not to a message (`docs/ui/text.md`, "Messages of
/// failure").
fn error_texts(tokens: &[(Token, usize)]) -> Vec<String> {
    let mut found = Vec::new();
    let mut name = String::new();
    let mut depth = 0;
    let is_error = |t: &Token| matches!(t, Token::Ident(n) if ERROR_NAMES.contains(&n.as_str()));
    for (k, (token, _)) in tokens.iter().enumerate() {
        match token {
            Token::Punct('(' | '[' | '{') => depth += 1,
            Token::Punct(')' | ']' | '}') => depth -= 1,
            Token::Punct('=') if depth == 1 => {
                if let Some((Token::Ident(n), _)) = k.checked_sub(1).and_then(|j| tokens.get(j)) {
                    name = n.clone();
                }
            }
            Token::Ident(method) if method == "to_string" => {
                let after_error =
                    k >= 2 && tokens[k - 1].0 == Token::Punct('.') && is_error(&tokens[k - 2].0);
                if after_error {
                    found.push(name.clone());
                }
            }
            Token::Ident(mac) if mac == "format" => {
                let writes_error = tokens[k + 1..]
                    .iter()
                    .take_while(|(t, _)| *t != Token::Punct(')'))
                    .any(|(t, _)| match t {
                        Token::Str(text, _) => ERROR_NAMES.iter().any(|e| {
                            text.contains(&format!("{{{e}}}")) || text.contains(&format!("{{{e}:"))
                        }),
                        t => is_error(t),
                    });
                if writes_error {
                    found.push(name.clone());
                }
            }
            _ => {}
        }
    }
    found
}

/// True if `chunk`, without the punctuation around it, is a word of letters. A word can
/// have an apostrophe or a hyphen inside.
fn is_word(chunk: &str) -> bool {
    let word = chunk
        .trim_start_matches(['(', '"', '\'', '“', '‘', '['])
        .trim_end_matches([
            '.', ',', ':', ';', '!', '?', ')', '"', '\'', '”', '’', '…', ']',
        ]);
    let mut letters = word.chars();
    !word.is_empty()
        && word
            .chars()
            .all(|c| c.is_alphabetic() || matches!(c, '\'' | '’' | '-'))
        && letters.next().is_some_and(char::is_alphabetic)
        && word.chars().next_back().is_some_and(char::is_alphabetic)
}

/// True if a string literal with `text` (as in the source) is UI text. Not UI text: an
/// address (`://`), a path (`~/`, `/`), a literal that starts with `#`, `.`, `-`, or `%`,
/// SQL ([`is_sql`]), and a literal of only placeholders. UI text: one capitalised word that
/// is not in CamelCase ("Cancel", "Done."), or two or more chunks (a placeholder is a chunk)
/// of which one is a word of two letters or more, or a short abbreviation ("p. {page}").
fn is_ui_text(text: &str) -> bool {
    if text.contains("://") || text.starts_with("~/") || text.starts_with(['/', '#', '.', '-', '%'])
    {
        return false;
    }
    if is_sql(text) {
        return false;
    }
    // Each placeholder of a format string is a chunk of its own.
    let mut plain = String::new();
    let mut depth = 0;
    let text = text
        .replace("{{", "")
        .replace("}}", "")
        .replace("\\n", " ")
        .replace("\\t", " ");
    for c in text.chars() {
        match c {
            '{' => {
                depth += 1;
                plain.push_str(" \u{1} ");
            }
            '}' => depth -= 1,
            _ if depth == 0 => plain.push(c),
            _ => {}
        }
    }
    let chunks: Vec<&str> = plain.split_whitespace().collect();
    let words: Vec<&str> = chunks.iter().copied().filter(|c| is_word(c)).collect();
    match chunks.as_slice() {
        [] => false,
        [one] => {
            // One capitalized word: "Cancel", "Acknowledgements", "Done.". Not an
            // identifier in CamelCase ("AboutWindow").
            let word = one.trim_end_matches(['.', '…', ':', '!', '?']);
            let mut chars = word.chars();
            is_word(one)
                && chars.next().is_some_and(char::is_uppercase)
                && word.chars().skip(1).any(char::is_lowercase)
                && !word.chars().skip(1).any(char::is_uppercase)
        }
        _ => {
            words
                .iter()
                .any(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 2)
                || chunks.iter().any(|c| is_abbreviation(c))
        }
    }
}

/// True if `chunk` is a short word with a full stop: "p.", "pp.", "~p.". Such a word is
/// UI text beside a placeholder ("p. {page}").
fn is_abbreviation(chunk: &str) -> bool {
    let Some(word) = chunk.trim_start_matches(['~', '(']).strip_suffix('.') else {
        return false;
    };
    (1..=3).contains(&word.chars().count()) && word.chars().all(char::is_alphabetic)
}

/// The first words of a statement of SQL, in capitals.
const SQL: [&str; 15] = [
    "SELECT",
    "INSERT",
    "UPDATE",
    "DELETE",
    "REPLACE",
    "PRAGMA",
    "CREATE",
    "DROP",
    "ALTER",
    "WITH",
    "BEGIN",
    "COMMIT",
    "ROLLBACK",
    "SAVEPOINT",
    "VACUUM",
];

/// True if `text` starts with a word of [`SQL`]: a statement of SQL, not UI text.
fn is_sql(text: &str) -> bool {
    let first = text.split_whitespace().next().unwrap_or("");
    SQL.contains(&first)
}

/// Each `.rs` file under `dir` that is not a test file, with its path from the root. A
/// program of `src/bin/` is a tool for developers, not the UI: the scan does not read it.
fn rust_files(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            let bin = path.file_name().is_some_and(|n| n == "bin")
                && path
                    .parent()
                    .and_then(Path::file_name)
                    .is_some_and(|n| n == "src");
            if bin || path.file_name().is_some_and(|n| n == "tests") {
                continue;
            }
            rust_files(root, &path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let relative = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            out.push((relative, path));
        }
    }
}

fn is_test_file(relative: &str) -> bool {
    relative.ends_with("_tests.rs") || relative.contains("/tests/")
}

/// The root of the repository, or `None` after a skip without the source tree.
fn root() -> Option<PathBuf> {
    ryn_test_rules::tree::source_tree()
}

/// Each scanned file with its literals and uses.
fn scanned(root: &Path) -> Vec<(String, Vec<Literal>, Vec<Use>)> {
    let mut files = Vec::new();
    for dir in SCANNED {
        rust_files(root, &root.join(dir), &mut files);
    }
    files
        .into_iter()
        .map(|(relative, path)| {
            let source = std::fs::read_to_string(&path).expect("a source file can be read");
            let (mut literals, mut uses) = scan(&source);
            if is_test_file(&relative) {
                literals.iter_mut().for_each(|l| l.excluded = true);
                uses.iter_mut().for_each(|u| u.test = true);
            }
            (relative, literals, uses)
        })
        .collect()
}

/// The list of `tests/text_in_code.txt`: each file with its count.
fn list() -> BTreeMap<String, usize> {
    LIST.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let (path, count) = line
                .rsplit_once(' ')
                .expect("a line of the list is a path and a count");
            (path.trim().to_owned(), count.parse().expect("a count"))
        })
        .collect()
}

#[test]
fn the_ui_text_of_the_code_is_only_in_the_files_of_the_list() {
    let Some(root) = root() else { return };
    let list = list();
    let mut failures = Vec::new();
    let mut found = BTreeMap::new();
    for (relative, literals, _) in scanned(&root) {
        let ui: Vec<&Literal> = literals
            .iter()
            .filter(|l| !l.excluded && is_ui_text(&l.text))
            .collect();
        if !ui.is_empty() {
            found.insert(relative.clone(), ui.len());
        }
        let allowed = list.get(&relative).copied().unwrap_or(0);
        if ui.len() > allowed {
            let mut message = format!(
                "{relative} has {} literals of UI text; the list allows {allowed}. Put the text in \
                 locales/en/ and use text! (docs/ui/text.md):",
                ui.len()
            );
            for literal in &ui {
                message.push_str(&format!(
                    "\n  {relative}:{}: \"{}\"",
                    literal.line, literal.text
                ));
            }
            failures.push(message);
        } else if ui.len() < allowed {
            failures.push(format!(
                "{relative} has {} literals of UI text: lower its count in \
                 crates/ryn-text/tests/text_in_code.txt from {allowed} to {}{}",
                ui.len(),
                ui.len(),
                if ui.is_empty() {
                    " (remove the line)"
                } else {
                    ""
                }
            ));
        }
    }
    for path in list.keys() {
        if !found.contains_key(path) && !root.join(path).is_file() {
            failures.push(format!(
                "{path} of crates/ryn-text/tests/text_in_code.txt does not exist: remove the line"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The variables of `pattern`, other than the variables of the terms that it uses.
fn pattern_variables(pattern: &ast::Pattern<&str>, out: &mut BTreeSet<String>) {
    for element in &pattern.elements {
        if let ast::PatternElement::Placeable { expression } = element {
            expression_variables(expression, out);
        }
    }
}

fn expression_variables(expression: &ast::Expression<&str>, out: &mut BTreeSet<String>) {
    match expression {
        ast::Expression::Inline(inline) => inline_variables(inline, out),
        ast::Expression::Select { selector, variants } => {
            inline_variables(selector, out);
            for variant in variants {
                pattern_variables(&variant.value, out);
            }
        }
    }
}

fn inline_variables(inline: &ast::InlineExpression<&str>, out: &mut BTreeSet<String>) {
    match inline {
        ast::InlineExpression::VariableReference { id } => {
            out.insert(id.name.to_owned());
        }
        ast::InlineExpression::FunctionReference { arguments, .. } => {
            arguments_variables(arguments, out)
        }
        ast::InlineExpression::TermReference {
            arguments: Some(arguments),
            ..
        } => arguments_variables(arguments, out),
        ast::InlineExpression::Placeable { expression } => expression_variables(expression, out),
        _ => {}
    }
}

fn arguments_variables(arguments: &ast::CallArguments<&str>, out: &mut BTreeSet<String>) {
    for positional in &arguments.positional {
        inline_variables(positional, out);
    }
    for named in &arguments.named {
        inline_variables(&named.value, out);
    }
}

/// Each message of `language` with its variables, and the file of each message.
fn messages(language: &str) -> BTreeMap<String, (String, BTreeSet<String>)> {
    let mut out = BTreeMap::new();
    for (file, source) in ryn_text::files(language) {
        let resource = match fluent_syntax::parser::parse(*source) {
            Ok(resource) | Err((resource, _)) => resource,
        };
        for entry in resource.body {
            if let ast::Entry::Message(message) = entry {
                let mut variables = BTreeSet::new();
                if let Some(value) = &message.value {
                    pattern_variables(value, &mut variables);
                }
                out.insert(message.id.name.to_owned(), ((*file).to_owned(), variables));
            }
        }
    }
    out
}

#[test]
fn each_message_of_the_code_is_in_english_with_its_arguments_and_each_english_message_is_used() {
    let Some(root) = root() else { return };
    let english = messages(ryn_text::DEFAULT_LANGUAGE);
    let mut failures = Vec::new();
    let mut used = BTreeSet::new();
    for (relative, _, uses) in scanned(&root) {
        for u in uses {
            if !u.test {
                used.insert(u.id.clone());
            }
            let Some((_, variables)) = english.get(&u.id) else {
                failures.push(format!(
                    "{relative}:{}: the message {} is not in locales/en/",
                    u.line, u.id
                ));
                continue;
            };
            let needed: BTreeSet<String> = variables
                .iter()
                .filter(|v| *v != ryn_text::SYSTEM_ARGUMENT)
                .cloned()
                .collect();
            let given: BTreeSet<String> = u
                .arguments
                .iter()
                .filter(|v| *v != ryn_text::SYSTEM_ARGUMENT)
                .cloned()
                .collect();
            if needed != given {
                failures.push(format!(
                    "{relative}:{}: the message {} needs the arguments {needed:?}, and the code \
                     gives {given:?}",
                    u.line, u.id
                ));
            }
        }
    }
    // A message that a tool declares to the systems is used. The tool checks its arguments.
    let mut declaring = Vec::new();
    for dir in DECLARING {
        rust_files(&root, &root.join(dir), &mut declaring);
    }
    for (relative, path) in declaring {
        if is_test_file(&relative) {
            continue;
        }
        let source = std::fs::read_to_string(&path).expect("a source file can be read");
        let (literals, _) = scan(&source);
        used.extend(
            literals
                .into_iter()
                .filter(|l| english.contains_key(&l.text))
                .map(|l| l.text),
        );
    }
    for (id, (file, _)) in &english {
        if !used.contains(id) {
            failures.push(format!(
                "locales/en/{file}: the message {id} is not used: remove it"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The names of the arguments that carry the words of the system: the text of an error of
/// Rust, of the system, of SQLite, or of a server (`docs/ui/text.md`, "Messages of failure").
const SYSTEM_WORDS: [&str; 2] = ["error", "detail"];

#[test]
fn no_message_takes_the_words_of_the_system() {
    let failures: Vec<String> = messages(ryn_text::DEFAULT_LANGUAGE)
        .into_iter()
        .flat_map(|(id, (file, variables))| {
            variables
                .into_iter()
                .filter(|v| SYSTEM_WORDS.contains(&v.as_str()))
                .map(move |v| {
                    format!(
                        "locales/en/{file}: the message {id} takes ${v}, the words of the \
                         system. Give the message of the fault as $reason, and write the words \
                         of the system to the log (docs/ui/text.md, \"Messages of failure\")"
                    )
                })
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn no_message_of_the_code_takes_the_text_of_an_error() {
    let Some(root) = root() else { return };
    let mut failures = Vec::new();
    for (relative, _, uses) in scanned(&root) {
        for u in uses.iter().filter(|u| !u.test) {
            for argument in &u.error_texts {
                failures.push(format!(
                    "{relative}:{}: the argument {argument} of the message {} is the text of an \
                     error. Give the message of its fault (Fault::message, or the message of \
                     the ApiError), and write the text of the error to the log \
                     (docs/ui/text.md, \"Messages of failure\")",
                    u.line, u.id
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_scan_finds_the_text_of_an_error_in_an_argument() {
    let source = r#"
        fn f(e: io::Error, error: Error, name: &str) {
            text!("a", reason = e.to_string().as_str());
            text!("b", reason = format!("{error}"), name = name);
            text!("c", reason = &format!("{}: {}", name, err));
            text!("d", name = name.to_string(), size = e.len());
        }
    "#;
    let (_, uses) = scan(source);
    let found: Vec<(&str, Vec<String>)> = uses
        .iter()
        .map(|u| (u.id.as_str(), u.error_texts.clone()))
        .collect();
    assert_eq!(
        found,
        [
            ("a", vec!["reason".to_owned()]),
            ("b", vec!["reason".to_owned()]),
            ("c", vec!["reason".to_owned()]),
            ("d", vec![]),
        ]
    );
}

#[test]
fn each_translation_has_only_messages_of_english() {
    let english = messages(ryn_text::DEFAULT_LANGUAGE);
    for language in ryn_text::languages() {
        for (id, (file, _)) in messages(language) {
            assert!(
                english.contains_key(&id),
                "locales/{language}/{file}: the message {id} is not in locales/en/"
            );
        }
    }
}

#[test]
fn the_scan_finds_ui_text_and_leaves_other_literals() {
    for text in [
        "About Readwyn",
        "Acknowledgements",
        "Cancel",
        "Done.",
        "Import…",
        "{count} books",
        "Version {version} ({month})",
        "On this Mac",
        "Can't open the book",
        "p. {page}",
        "~p. {page}",
        "pp. {first}–{last}",
        "{} pt",
    ] {
        assert!(is_ui_text(text), "{text}");
    }
    for text in [
        "",
        "about-home",
        "cmd-w",
        "AboutWindow",
        "CFBundleVersion",
        "https://readwyn.com",
        "/usr/share/fonts",
        "~/Library/Application Support",
        "{:.1}",
        "{} {}",
        "tile-{index}",
        "{}.png",
        "x",
        "readwyn.com",
        "g g",
        "#ffffff",
        "normal,build,dev",
        "SELECT name FROM books WHERE id = ?1",
        "INSERT OR REPLACE INTO segments (name, len) VALUES (?1, ?2)",
        "UPDATE books SET title = ?2 WHERE id = ?1",
        "DELETE FROM {table}",
        "PRAGMA user_version",
        "CREATE TABLE IF NOT EXISTS books (id INTEGER PRIMARY KEY)",
        "WITH RECURSIVE parts AS (SELECT 1)",
    ] {
        assert!(!is_ui_text(text), "{text}");
    }
}

#[test]
fn a_program_of_src_bin_is_a_tool_and_the_scan_does_not_read_it() {
    let Some(root) = root() else { return };
    let mut files = Vec::new();
    rust_files(&root, &root.join("crates/ryn-client/src"), &mut files);
    let paths: Vec<&str> = files
        .iter()
        .map(|(relative, _)| relative.as_str())
        .collect();
    assert!(
        paths.contains(&"crates/ryn-client/src/client.rs"),
        "{paths:?}"
    );
    assert!(!paths.iter().any(|p| p.contains("/src/bin/")), "{paths:?}");
}

/// The attribute `#[error("...")]` of `thiserror` is an attribute: the scan does not read
/// it. The errors of `ImportError`, `FormatError`, and the others are errors for developers.
/// If the UI shows one, the code that shows it gives a message of its own
/// (`core-calibre-not-a-library` for `ImportError::NotALibrary`).
#[test]
fn the_scan_leaves_developer_text_tests_attributes_and_ids() {
    let source = r##"
        #[path = "about_tests.rs"]
        fn f() {
            let a = "Shown Text";
            let b = x.expect("Never Shown");
            panic!("Never Shown");
            eprintln!("Never Shown {x}");
            let c = text!("about-title");
            let d = ryn_text::text!("library-books", count = n, title = "Also Shown");
            let o = ryn_text::text_in!(wanted, "languages-offer", size = s);
            let e = b"Byte String";
            let f = r#"Raw "Shown""#;
            // Not UI text: a font family.
            let g = "Geist Mono";
            let h = "Geist Oblique"; // Not UI text: a font family after the literal.
            div().debug_selector(|| "Never Shown".into());
            // Not UI text: the names of a table of data.
            const NAMES: [&str; 3] = [
                "Never Shown",
                "Never Shown",
                "Never Shown",
            ];
            let i = f(&NAMES, "Shown After The Table");
        }
        #[cfg(test)]
        mod tests {
            fn t() { let x = "Never Shown"; let y = text!("in-a-test"); }
        }
        fn after() { let z = "Shown Again"; }
    "##;
    let (literals, uses) = scan(source);
    let shown: Vec<&str> = literals
        .iter()
        .filter(|l| !l.excluded)
        .map(|l| l.text.as_str())
        .collect();
    assert_eq!(
        shown,
        [
            "Shown Text",
            "Also Shown",
            "Raw \"Shown\"",
            "Shown After The Table",
            "Shown Again"
        ]
    );
    let ids: Vec<(&str, Vec<&String>, bool)> = uses
        .iter()
        .map(|u| (u.id.as_str(), u.arguments.iter().collect(), u.test))
        .collect();
    let count = "count".to_owned();
    let title = "title".to_owned();
    let size = "size".to_owned();
    assert_eq!(
        ids,
        [
            ("about-title", vec![], false),
            ("library-books", vec![&count, &title], false),
            ("languages-offer", vec![&size], false),
            ("in-a-test", vec![], true),
        ]
    );
}
