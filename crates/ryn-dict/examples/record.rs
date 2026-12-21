//! Records the parser fixtures from the dictionaries of this Mac.
//!
//! Usage: `record DIR [NAME=TERM]...`. For each term it writes `DIR/NAME.txt`, the text
//! of `DCSCopyTextDefinition`, and `DIR/NAME.terms`, the answers of
//! `DCSGetTermRangeInString` to the questions that the parser asks about that text.
//! Without terms it records the fixtures of `tests/parse.rs`. The lookup of "gave up"
//! asks for the definition of "give up", so `gave-up` records "give up".
//!
//! The fixtures are private files (`ryn_test_rules::private`): `DIR` is a folder of the clone
//! of the private repository. Run it on the host for `crates/ryn-dict/tests/fixtures/ode`
//! (Oxford Dictionary of English) and in the VM for `crates/ryn-dict/tests/fixtures/noad`
//! (New Oxford American Dictionary).

#[cfg(target_os = "macos")]
fn main() {
    use ryn_dict::Lexicon;
    use ryn_dict::macos::MacDictionary;
    use ryn_dict::record::Recorder;

    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let Some(dir) = arguments.first() else {
        eprintln!("usage: record DIR [NAME=TERM]...");
        std::process::exit(2);
    };
    let mut pairs: Vec<(String, String)> = arguments[1..]
        .iter()
        .filter_map(|a| a.split_once('='))
        .map(|(name, term)| (name.to_owned(), term.to_owned()))
        .collect();
    if pairs.is_empty() {
        pairs = [
            ("forlornness", "forlornness"),
            ("wadded", "wadded"),
            ("crying", "crying"),
            ("a-priori", "a priori"),
            ("deus-ex-machina", "deus ex machina"),
            ("gave-up", "give up"),
        ]
        .iter()
        .map(|(n, t)| (n.to_string(), t.to_string()))
        .collect();
    }
    let dir = std::path::Path::new(dir);
    std::fs::create_dir_all(dir).unwrap();
    for (name, term) in pairs {
        let Some(text) = MacDictionary.definition(&term) else {
            eprintln!("{name}: no entry for {term:?}");
            continue;
        };
        let recorder = Recorder::default();
        let terms = |question: &str| {
            recorder.ask(question, |q| {
                let range = MacDictionary.term_at(q, 0)?;
                (range.start == 0).then(|| q.chars().take(range.end).map(char::len_utf8).sum())
            })
        };
        let entry = ryn_dict::parse::parse(&text, MacDictionary.name(), &terms);
        std::fs::write(dir.join(format!("{name}.txt")), &text).unwrap();
        std::fs::write(dir.join(format!("{name}.terms")), recorder.to_text()).unwrap();
        println!(
            "{name}: {} ({} phrases)",
            entry.as_ref().map_or("no entry", |e| e.headword.as_str()),
            entry.as_ref().map_or(0, |e| e.phrases.len())
        );
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("record needs the macOS Dictionary");
    std::process::exit(1);
}
