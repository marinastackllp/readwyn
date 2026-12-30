use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use fluent_syntax::ast;

/// If the UI shows a text of another crate, add its folder here.
/// `ryn-cli` stays out: its help and its JSON keys stay in English, so that an agent and a script
/// read the same words in every language.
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

const DECLARING: [&str; 1] = ["tools/language-declarations/src"];

const LIST: &str = include_str!("../text_in_code.txt");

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

/// A line comment with this text marks the literals of its line and of the next line as not UI
/// text. Write the reason after it.
const MARKER: &str = "not ui text";

#[derive(Debug, Clone, Copy, PartialEq)]
enum Token<'a> {
    Ident(&'a str),
    Punct(char),
    Str(&'a str, bool),
    Comment(&'a str),
    Other,
}

/// Outside the texts and the comments, Rust has other than ASCII only in names.
fn in_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || !byte.is_ascii()
}

fn tokens(source: &str) -> Vec<(Token<'_>, usize)> {
    let bytes = source.as_bytes();
    let mut out = Vec::new();
    let mut line = 1;
    let mut i = 0;
    let at = |i: usize| bytes.get(i).copied();
    let word_end = |i: usize| {
        let rest = bytes[i..].iter().position(|b| !in_word(*b));
        rest.map_or(bytes.len(), |n| i + n)
    };
    let lines_of = |text: &str| text.bytes().filter(|b| *b == b'\n').count();
    while let Some(c) = at(i) {
        let start_line = line;
        if c == b'\n' {
            line += 1;
            i += 1;
        } else if c.is_ascii_whitespace() {
            i += 1;
        } else if c == b'/' && at(i + 1) == Some(b'/') {
            let end = source[i..].find('\n').map_or(source.len(), |n| i + n);
            out.push((Token::Comment(&source[i..end]), start_line));
            i = end;
        } else if c == b'/' && at(i + 1) == Some(b'*') {
            let mut depth = 0;
            while let Some(c) = at(i) {
                if c == b'/' && at(i + 1) == Some(b'*') {
                    depth += 1;
                    i += 2;
                } else if c == b'*' && at(i + 1) == Some(b'/') {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    line += usize::from(c == b'\n');
                    i += 1;
                }
            }
        } else if c == b'"' {
            let (text, end) = quoted(source, i + 1, 0, true);
            line += lines_of(text);
            out.push((Token::Str(text, false), start_line));
            i = end;
        } else if c == b'\'' {
            let letter = source[i + 1..].chars().next().map_or(0, char::len_utf8);
            if at(i + 1) == Some(b'\\') {
                let from = (i + 3).min(source.len());
                let end = bytes[from..].iter().position(|b| *b == b'\'');
                i = end.map_or(source.len(), |n| from + n + 1);
                out.push((Token::Other, start_line));
            } else if at(i + 1 + letter) == Some(b'\'') {
                i += letter + 2;
                out.push((Token::Other, start_line));
            } else {
                i += 1;
            }
        } else if c.is_ascii_digit() {
            i = word_end(i);
            out.push((Token::Other, start_line));
        } else if in_word(c) {
            let end = word_end(i);
            let word = &source[i..end];
            let raw = matches!(word, "r" | "br" | "cr");
            let prefixed = matches!(word, "b" | "c");
            if raw && matches!(at(end), Some(b'"' | b'#')) {
                let hashes = bytes[end..].iter().take_while(|b| **b == b'#').count();
                let (text, after) = quoted(source, end + hashes + 1, hashes, false);
                line += lines_of(text);
                out.push((Token::Str(text, word != "r"), start_line));
                i = after;
            } else if prefixed && at(end) == Some(b'"') {
                let (text, after) = quoted(source, end + 1, 0, true);
                line += lines_of(text);
                out.push((Token::Str(text, true), start_line));
                i = after;
            } else {
                out.push((Token::Ident(word), start_line));
                i = end;
            }
        } else {
            out.push((Token::Punct(char::from(c)), start_line));
            i += 1;
        }
    }
    out
}

fn quoted(source: &str, from: usize, hashes: usize, escapes: bool) -> (&str, usize) {
    let bytes = source.as_bytes();
    let mut i = from;
    while let Some(c) = bytes.get(i) {
        if escapes && *c == b'\\' {
            i += 2;
            continue;
        }
        let closed = *c == b'"'
            && bytes
                .get(i + 1..i + 1 + hashes)
                .is_some_and(|h| h.iter().all(|b| *b == b'#'));
        if closed {
            return (&source[from..i], i + 1 + hashes);
        }
        i += 1;
    }
    (source.get(from..).unwrap_or(""), source.len())
}

#[derive(Debug)]
struct Literal<'a> {
    line: usize,
    text: &'a str,
    excluded: bool,
}

#[derive(Debug)]
struct Use<'a> {
    line: usize,
    id: &'a str,
    arguments: BTreeSet<&'a str>,
    error_texts: Vec<String>,
    test: bool,
}

/// `test`, `developer`, and `marked` are also true inside a frame that has them.
struct Frame<'a> {
    unnamed: bool,
    id_argument: Option<usize>,
    test: bool,
    developer: bool,
    marked: bool,
    argument: usize,
    id: Option<&'a str>,
    names: BTreeSet<&'a str>,
    line: usize,
    start: usize,
}

fn id_argument(last: &str) -> Option<usize> {
    match last {
        "text!" => Some(0),
        "text_in!" => Some(1),
        _ => None,
    }
}

fn scan(source: &str) -> (Vec<Literal<'_>>, Vec<Use<'_>>) {
    let tokens = tokens(source);
    let mut literals = Vec::new();
    let mut uses = Vec::new();
    let marked: BTreeSet<usize> = tokens
        .iter()
        .filter(|(token, _)| {
            matches!(token, Token::Comment(text) if text.to_ascii_lowercase().contains(MARKER))
        })
        .flat_map(|(_, line)| [*line, *line + 1])
        .collect();
    let mut stack: Vec<Frame> = Vec::new();
    let mut pending_test = false;
    let ident = |k: usize| match tokens.get(k) {
        Some((Token::Ident(name), _)) => Some(*name),
        _ => None,
    };
    let punct = |k: usize| match tokens.get(k) {
        Some((Token::Punct(c), _)) => Some(*c),
        _ => None,
    };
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
                    name.insert_str(0, "::");
                    name.insert_str(0, segment);
                    k -= 3;
                }
                None => break,
            }
        }
        name
    };
    for (k, (token, line)) in tokens.iter().enumerate() {
        match token {
            Token::Punct('#') => {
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
                            Token::Ident(w) => words.push(*w),
                            _ => {}
                        }
                    }
                    if words.contains(&"test") && !words.contains(&"not") {
                        pending_test = true;
                    }
                }
            }
            Token::Punct(open @ ('(' | '[' | '{')) => {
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
                let last = name.rsplit("::").next().unwrap_or_default();
                let developer =
                    DEVELOPER_TEXT.contains(&last) || DEVELOPER_TEXT.contains(&name.as_str());
                let outer = stack.last();
                stack.push(Frame {
                    unnamed: name.is_empty(),
                    id_argument: id_argument(last),
                    test: test || outer.is_some_and(|f| f.test),
                    developer: developer || outer.is_some_and(|f| f.developer),
                    marked: marked.contains(line) || outer.is_some_and(|f| f.marked),
                    argument: 0,
                    id: None,
                    names: BTreeSet::new(),
                    line: *line,
                    start: k,
                });
            }
            Token::Punct(')' | ']' | '}') => {
                if let Some(frame) = stack.pop()
                    && frame.id_argument.is_some()
                    && let Some(id) = frame.id
                {
                    uses.push(Use {
                        line: frame.line,
                        id,
                        arguments: frame.names,
                        error_texts: error_texts(&tokens[frame.start..k]),
                        test: frame.test,
                    });
                }
            }
            Token::Punct(',') => {
                if let Some(frame) = stack.last_mut() {
                    frame.argument += 1;
                }
            }
            Token::Punct(';') => {
                if pending_test && stack.last().is_none_or(|f| f.unnamed) {
                    pending_test = false;
                }
            }
            Token::Punct('=') => {
                if let Some(frame) = stack.last_mut()
                    && frame.id_argument.is_some_and(|at| frame.argument > at)
                    && punct(k + 1) != Some('=')
                    && let Some(name) = k.checked_sub(1).and_then(ident)
                {
                    frame.names.insert(name);
                }
            }
            Token::Str(text, byte) => {
                let mut id = false;
                if let Some(frame) = stack.last_mut()
                    && frame.id_argument == Some(frame.argument)
                {
                    frame.id = Some(text);
                    id = true;
                }
                let excluded = stack
                    .last()
                    .is_some_and(|f| f.test || f.developer || f.marked);
                literals.push(Literal {
                    line: *line,
                    text,
                    excluded: *byte || excluded || id || marked.contains(line),
                });
            }
            _ => {}
        }
    }
    (literals, uses)
}

const ERROR_NAMES: [&str; 6] = ["e", "err", "error", "io_error", "source", "cause"];

fn error_texts(tokens: &[(Token<'_>, usize)]) -> Vec<String> {
    let mut found = Vec::new();
    let mut name = "";
    let mut depth = 0;
    let is_error = |t: &Token| matches!(t, Token::Ident(n) if ERROR_NAMES.contains(n));
    for (k, (token, _)) in tokens.iter().enumerate() {
        match token {
            Token::Punct('(' | '[' | '{') => depth += 1,
            Token::Punct(')' | ']' | '}') => depth -= 1,
            Token::Punct('=') if depth == 1 => {
                if let Some((Token::Ident(n), _)) = k.checked_sub(1).and_then(|j| tokens.get(j)) {
                    name = n;
                }
            }
            Token::Ident(method) if *method == "to_string" => {
                let after_error =
                    k >= 2 && tokens[k - 1].0 == Token::Punct('.') && is_error(&tokens[k - 2].0);
                if after_error {
                    found.push(name.to_owned());
                }
            }
            Token::Ident(mac) if *mac == "format" => {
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
                    found.push(name.to_owned());
                }
            }
            _ => {}
        }
    }
    found
}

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

fn is_ui_text(text: &str) -> bool {
    if text.contains("://") || text.starts_with("~/") || text.starts_with(['/', '#', '.', '-', '%'])
    {
        return false;
    }
    if is_sql(text) {
        return false;
    }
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

fn is_abbreviation(chunk: &str) -> bool {
    let Some(word) = chunk.trim_start_matches(['~', '(']).strip_suffix('.') else {
        return false;
    };
    (1..=3).contains(&word.chars().count()) && word.chars().all(char::is_alphabetic)
}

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

fn is_sql(text: &str) -> bool {
    let first = text.split_whitespace().next().unwrap_or("");
    SQL.contains(&first)
}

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

/// The tests and the code that only tests build.
fn is_test_file(relative: &str) -> bool {
    let name = relative.rsplit('/').next().unwrap_or_default();
    name.ends_with("_tests.rs") || name.starts_with("test_") || relative.contains("/tests/")
}

fn root() -> Option<PathBuf> {
    ryn_test_rules::tree::source_tree()
}

fn names_a_message(source: &str) -> bool {
    source.contains("text!") || source.contains("text_in!")
}

fn source_files(root: &Path) -> impl Iterator<Item = (String, String)> {
    let mut files = Vec::new();
    for dir in SCANNED {
        rust_files(root, &root.join(dir), &mut files);
    }
    files.into_iter().map(|(relative, path)| {
        let source = std::fs::read_to_string(&path).expect("a source file can be read");
        (relative, source)
    })
}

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
    for (relative, source) in source_files(&root) {
        if is_test_file(&relative) {
            continue;
        }
        let (literals, _) = scan(&source);
        let ui: Vec<&Literal> = literals
            .iter()
            .filter(|l| !l.excluded && is_ui_text(l.text))
            .collect();
        if !ui.is_empty() {
            found.insert(relative.clone(), ui.len());
        }
        let allowed = list.get(&relative).copied().unwrap_or(0);
        if ui.len() > allowed {
            let mut message = format!(
                "{relative} has {} literals of UI text; the list allows {allowed}. Put the text in \
                 locales/en/ and use text! (docs/information/text.md):",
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
    for (relative, source) in source_files(&root).filter(|(_, source)| names_a_message(source)) {
        let test_file = is_test_file(&relative);
        for u in scan(&source).1 {
            if !u.test && !test_file {
                used.insert(u.id.to_owned());
            }
            let Some((_, variables)) = english.get(u.id) else {
                failures.push(format!(
                    "{relative}:{}: the message {} is not in locales/en/",
                    u.line, u.id
                ));
                continue;
            };
            let shown = |v: &&str| *v != ryn_text::SYSTEM_ARGUMENT;
            let needed: BTreeSet<&str> =
                variables.iter().map(String::as_str).filter(shown).collect();
            let given: BTreeSet<&str> = u.arguments.iter().copied().filter(shown).collect();
            if needed != given {
                failures.push(format!(
                    "{relative}:{}: the message {} needs the arguments {needed:?}, and the code \
                     gives {given:?}",
                    u.line, u.id
                ));
            }
        }
    }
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
                .filter(|l| english.contains_key(l.text))
                .map(|l| l.text.to_owned()),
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
                         of the system to the log (docs/information/text.md, \"Messages of failure\")"
                    )
                })
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn no_message_names_a_process_or_a_socket() {
    // Only readwyn-cli gets this message.
    const NOT_FOR_USERS: &str = "server-not-the-command-host = ";
    let internal = ["process", "processes", "socket", "sockets"];
    let mut failures = Vec::new();
    for (file, source) in ryn_text::files(ryn_text::DEFAULT_LANGUAGE) {
        for line in source.lines() {
            let text = line.split_once(" = ").map_or(line, |(_, text)| text);
            let names_one = text
                .split(|c: char| !c.is_alphabetic())
                .any(|word| internal.contains(&word.to_lowercase().as_str()));
            if names_one && !line.starts_with('#') && !line.starts_with(NOT_FOR_USERS) {
                failures.push(format!("locales/en/{file}: {line}"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "docs/information/text.md, \"Messages of failure\":\n{}",
        failures.join("\n")
    );
}

#[test]
fn no_message_of_the_code_takes_the_text_of_an_error() {
    let Some(root) = root() else { return };
    let mut failures = Vec::new();
    let files = source_files(&root);
    for (relative, source) in files.filter(|(_, source)| names_a_message(source)) {
        if is_test_file(&relative) {
            continue;
        }
        for u in scan(&source).1.iter().filter(|u| !u.test) {
            for argument in &u.error_texts {
                failures.push(format!(
                    "{relative}:{}: the argument {argument} of the message {} is the text of an \
                     error. Give the message of its fault (Fault::message, or the message of \
                     the ApiError), and write the text of the error to the log \
                     (docs/information/text.md, \"Messages of failure\")",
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
    let found: Vec<(&str, Vec<String>)> =
        uses.iter().map(|u| (u.id, u.error_texts.clone())).collect();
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
        .map(|l| l.text)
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
    let ids: Vec<(&str, Vec<&str>, bool)> = uses
        .iter()
        .map(|u| (u.id, u.arguments.iter().copied().collect(), u.test))
        .collect();
    assert_eq!(
        ids,
        [
            ("about-title", vec![], false),
            ("library-books", vec!["count", "title"], false),
            ("languages-offer", vec!["size"], false),
            ("in-a-test", vec![], true),
        ]
    );
}
