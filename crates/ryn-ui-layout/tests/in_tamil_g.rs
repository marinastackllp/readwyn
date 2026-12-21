//! The line breaks of group G of the Tamil review (`docs/ui/text.md`, "The check of the
//! screens in each language"): a Latin name with a Tamil case suffix ("calibre-இலிருந்து")
//! is one word, and a line does not break after its hyphen (U21, `docs/ui/text.md`, "Line
//! breaks"). The language of a process is set once, before its first text, so these tests
//! have a binary of their own. Each test sets Tamil at its start: the call is a no-op after
//! the first.

use ryn_text::line_break::{break_points, unbreakable_parts};
use ryn_text::text;

fn in_tamil() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ta".to_owned(),
        wanted: "ta".to_owned(),
    });
}

/// True for a letter or a sign of the Tamil block.
fn is_tamil(c: char) -> bool {
    ('\u{0B80}'..='\u{0BFF}').contains(&c)
}

/// The last slide of the introduction broke "“calibre-" / "இலிருந்து இறக்குமதிசெய்”"
/// (intro-start-reading): the name and its suffix stay one part.
#[test]
fn the_import_from_calibre_of_the_introduction_is_one_word() {
    in_tamil();
    let sentence = text!("intro-slide-start-sentence");
    assert!(sentence.contains("calibre-இலிருந்து"), "{sentence}");
    let parts: Vec<&str> = unbreakable_parts(sentence)
        .into_iter()
        .map(|(_, part)| part)
        .collect();
    assert!(parts.contains(&"“calibre-இலிருந்து"), "{parts:?}");
}

/// Each word of the Tamil messages with a hyphen between a Latin name or a number and a
/// Tamil suffix ("Kobo-இல்", "Kindle-க்கு", "5-இல்", "{ $title }-ஐ") has no place of a line
/// break after its hyphen.
#[test]
fn no_tamil_message_breaks_between_a_name_and_its_suffix() {
    in_tamil();
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../locales/ta");
    let mut joined = 0;
    let mut faults = Vec::new();
    for entry in std::fs::read_dir(&folder).expect("the Tamil messages") {
        let path = entry.expect("a file of the Tamil messages").path();
        if path.extension().is_none_or(|e| e != "ftl") {
            continue;
        }
        let source = std::fs::read_to_string(&path).expect("a file of the Tamil messages");
        for word in source.split_whitespace() {
            let chars: Vec<(usize, char)> = word.char_indices().collect();
            for three in chars.windows(3) {
                let [(_, before), (_, hyphen), (at, after)] = [three[0], three[1], three[2]];
                if hyphen == '-' && before.is_ascii() && is_tamil(after) {
                    joined += 1;
                    if break_points(word).contains(&at) {
                        faults.push(word.to_owned());
                    }
                }
            }
        }
    }
    assert!(joined > 100, "the messages have {joined} such words");
    assert!(
        faults.is_empty(),
        "a line breaks after the hyphen of {faults:?}"
    );
}
