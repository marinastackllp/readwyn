//! Open English WordNet for offline use: the index that the download builds, and the
//! lookup in it.
//!
//! The fixture `tests/fixtures/wordnet.xml` is synthetic: entries in the WN-LMF format of
//! Open English WordNet, with definitions and examples written for the test. It has a
//! French lexicon and an entry without a definition.

use std::io::Write;
use std::path::Path;
use std::time::Duration;

use flate2::Compression;
use flate2::write::GzEncoder;
use ryn_api::{Derivative, Entry, Sense};
use ryn_dict::wordnet::{NAME, NOTICE, WordNet};
use ryn_dict::{Dictionary, Offline};

fn fixture() -> Vec<u8> {
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/wordnet.xml")).unwrap()
}

fn gzip(data: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

fn offline(dictionary: &WordNet) -> &dyn Offline {
    dictionary
        .offline()
        .expect("Open English WordNet is downloaded")
}

fn installed() -> (tempfile::TempDir, WordNet) {
    let dir = tempfile::tempdir().unwrap();
    let dictionary = WordNet::new(dir.path());
    assert!(!dictionary.available());
    offline(&dictionary)
        .install(&mut &gzip(&fixture())[..])
        .unwrap();
    assert!(dictionary.available());
    (dir, dictionary)
}

fn entry(dictionary: &WordNet, term: &str) -> Entry {
    dictionary
        .entry(term)
        .unwrap_or_else(|| panic!("an entry for {term}"))
}

fn readings(
    dictionary: &WordNet,
    paragraph: &str,
    word: &str,
) -> Vec<(String, u32, u32, Option<String>)> {
    let at = paragraph[..paragraph.find(word).unwrap()].chars().count() + 1;
    let lookup = dictionary.look_up(paragraph, at).expect("a lookup");
    assert_eq!(lookup.source, NAME);
    lookup
        .readings
        .into_iter()
        .map(|r| (r.text, r.start, r.end, r.entry.map(|e| e.headword)))
        .collect()
}

fn reading(text: &str, start: u32, headword: Option<&str>) -> (String, u32, u32, Option<String>) {
    (
        text.into(),
        start,
        start + text.chars().count() as u32,
        headword.map(str::to_owned),
    )
}

fn sense(number: Option<u32>, text: &str, example: Option<&str>) -> Sense {
    Sense {
        number,
        label: None,
        text: text.into(),
        example: example.map(str::to_owned),
        subsenses: Vec::new(),
    }
}

#[test]
fn the_file_installs_from_gzip_or_plain_xml_and_keeps_english_only() {
    let (_dir, dictionary) = installed();
    // The French lexicon has "chat", and a noun "give": neither is in the index.
    assert!(dictionary.entry("chat").is_none());
    let parts: Vec<String> = entry(&dictionary, "give")
        .parts
        .into_iter()
        .map(|p| p.name)
        .collect();
    assert_eq!(parts, ["verb"]);
    assert!(offline(&dictionary).disk_size() > 0);

    let dir = tempfile::tempdir().unwrap();
    let plain = WordNet::new(dir.path());
    offline(&plain).install(&mut &fixture()[..]).unwrap();
    assert_eq!(entry(&plain, "give").headword, "give");
    assert!(WordNet::new(dir.path()).available());
}

#[test]
fn an_entry_has_its_pronunciation_senses_first_example_and_derived_words() {
    let (_dir, dictionary) = installed();
    let give = entry(&dictionary, "give");
    assert_eq!(give.headword, "give");
    assert_eq!(give.source, NAME);
    // The pronunciation of `US`: the lemma has no pronunciation without a variety.
    assert_eq!(give.pronunciation.as_deref(), Some("ɡɪv"));
    assert_eq!(give.parts.len(), 1);
    assert_eq!(give.parts[0].name, "verb");
    assert_eq!(
        give.parts[0].senses,
        [
            // The first example, without its `dc:source`.
            sense(
                Some(1),
                "hand a thing to a person so that they hold it",
                Some("she gave him the letter"),
            ),
            sense(Some(2), "offer time or work for a cause", None),
        ]
    );
    // Each derived word once, in the order of the senses; not the antonym.
    assert_eq!(
        give.derivatives,
        [
            Derivative {
                word: "giver".into(),
                part_of_speech: "noun".into(),
            },
            Derivative {
                word: "giving".into(),
                part_of_speech: "noun".into(),
            },
        ]
    );
    assert_eq!(give.origin, None);
    assert!(give.parent.is_none());
    assert!(give.phrases.is_empty());
    // A pronunciation without a variety comes first.
    assert_eq!(
        entry(&dictionary, "goose").pronunciation.as_deref(),
        Some("ɡuːs")
    );
}

#[test]
fn one_headword_in_two_parts_of_speech_keeps_the_order_of_the_file() {
    let (_dir, dictionary) = installed();
    let look = entry(&dictionary, "look");
    let parts: Vec<&str> = look.parts.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(parts, ["noun", "verb"]);
    // The only sense of a part of speech has no number.
    assert_eq!(look.parts[0].senses[0].number, None);
}

#[test]
fn an_irregular_or_a_regular_form_gives_the_entry_of_its_base_form() {
    let (_dir, dictionary) = installed();
    for (form, base) in [
        ("gave", "give"),
        ("given", "give"),
        ("geese", "goose"),
        ("looked", "look"),
        ("boxes", "box"),
        ("running", "run"),
        ("Gave", "give"),
    ] {
        assert_eq!(entry(&dictionary, form).headword, base, "{form}");
        let paragraph = format!("and then {form} again");
        assert_eq!(
            readings(&dictionary, &paragraph, form),
            [reading(form, 9, Some(base))],
            "{form}"
        );
    }
    // A candidate of the rules counts only in its part of speech: "boxing" would be the
    // verb "box", and the index has "box" as a noun only.
    assert!(dictionary.entry("boxing").is_none());
}

#[test]
fn a_phrase_of_a_form_comes_before_the_word() {
    let (_dir, dictionary) = installed();
    let paragraph = "they looked up the word";
    assert_eq!(
        readings(&dictionary, paragraph, "looked"),
        [
            reading("looked up", 5, Some("look up")),
            reading("looked", 5, Some("look")),
        ]
    );
    let paragraph = "In the end she gave up and went home.";
    assert_eq!(
        readings(&dictionary, paragraph, "gave"),
        [
            reading("gave up", 15, Some("give up")),
            reading("gave", 15, Some("give")),
        ]
    );
    assert_eq!(
        readings(&dictionary, paragraph, "up")[0],
        reading("gave up", 15, Some("give up"))
    );
    assert_eq!(
        readings(&dictionary, "he gave back the book", "gave"),
        [
            reading("gave back", 3, Some("give back")),
            reading("gave", 3, Some("give")),
        ]
    );
    assert_eq!(entry(&dictionary, " gave  up ").headword, "give up");
}

#[test]
fn a_word_that_is_a_lemma_and_a_form_shows_its_own_entry_first() {
    let (_dir, dictionary) = installed();
    assert_eq!(
        readings(&dictionary, "they found it there", "found"),
        [
            reading("found", 5, Some("found")),
            reading("found", 5, Some("find")),
        ]
    );
    assert_eq!(entry(&dictionary, "found").headword, "found");
}

#[test]
fn a_possessive_in_a_phrase_reads_as_ones() {
    let (_dir, dictionary) = installed();
    let paragraph = "and left to “find their feet” among them";
    assert_eq!(
        readings(&dictionary, paragraph, "find"),
        [
            reading("find their feet", 13, Some("find one's feet")),
            reading("find", 13, Some("find")),
        ]
    );
    assert_eq!(
        entry(&dictionary, "find her feet").headword,
        "find one's feet"
    );
}

#[test]
fn a_capitalized_word_shows_the_lower_case_entries_first() {
    let (_dir, dictionary) = installed();
    let may = entry(&dictionary, "May");
    assert_eq!(may.headword, "may");
    let senses: Vec<&str> = may.parts[0]
        .senses
        .iter()
        .map(|s| s.text.as_str())
        .collect();
    assert_eq!(
        senses,
        [
            "a shrub of the test garden",
            "the fifth month of the test year"
        ]
    );
    let senses: Vec<String> = entry(&dictionary, "may").parts[0]
        .senses
        .iter()
        .map(|s| s.text.clone())
        .collect();
    assert_eq!(senses, ["a shrub of the test garden"]);
}

#[test]
fn a_word_without_an_entry_and_a_position_off_a_word() {
    let (_dir, dictionary) = installed();
    assert_eq!(
        readings(&dictionary, "when Mrs. Casaubon is discovered", "Casaubon"),
        [reading("Casaubon", 10, None)]
    );
    assert!(dictionary.look_up("when Mrs. Casaubon", 4).is_none());
    assert!(dictionary.entry("nogloss").is_none());
    assert!(dictionary.entry("").is_none());
}

/// The fixture with `from` replaced by `to`.
fn changed(from: &str, to: &str) -> Vec<u8> {
    String::from_utf8(fixture())
        .unwrap()
        .replacen(from, to, 1)
        .into_bytes()
}

#[test]
fn a_failed_install_keeps_the_data_that_is_there() {
    let (dir, dictionary) = installed();
    let data = gzip(&fixture());
    let doctype = "WN-LMF-1.5.dtd\">";
    let failing: Vec<(&str, Vec<u8>)> = vec![
        ("a file cut in the middle", data[..data.len() / 2].to_vec()),
        (
            "XML cut in the middle",
            fixture()[..fixture().len() / 2].to_vec(),
        ),
        (
            "a file without an English lexicon",
            changed("language=\"en\"", "language=\"de\""),
        ),
        (
            "a web page",
            b"<!DOCTYPE html><html><body>Sign in</body></html>".to_vec(),
        ),
        (
            "a DTD with an entity",
            changed(doctype, "WN-LMF-1.5.dtd\" [<!ENTITY e \"x\">]>"),
        ),
        (
            "an external entity",
            changed(
                doctype,
                "WN-LMF-1.5.dtd\" [<!ENTITY e SYSTEM \"/etc/hosts\">]>",
            )
            .into_iter()
            .collect::<Vec<u8>>(),
        ),
        (
            "a reference to an entity that the file does not declare",
            changed("writtenForm=\"box\"", "writtenForm=\"&e;\""),
        ),
        (
            "an element over its bound",
            changed(
                "<Definition>a container",
                &format!("<Definition>{}", "a".repeat(100_000)),
            ),
        ),
    ];
    for (what, data) in failing {
        assert!(
            offline(&dictionary).install(&mut &data[..]).is_err(),
            "{what} installs"
        );
        assert!(dictionary.available(), "{what}");
        assert_eq!(entry(&dictionary, "give").headword, "give", "{what}");
    }
    let files: Vec<String> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|f| f.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(files, ["WordNet"]);
    let mut kept: Vec<String> = std::fs::read_dir(dir.path().join("WordNet"))
        .unwrap()
        .map(|f| f.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    kept.sort();
    assert_eq!(kept, ["WNDB_License.txt", "wordnet.db"]);
}

#[test]
fn remove_deletes_the_index_and_an_unfinished_download() {
    let (dir, dictionary) = installed();
    let installed_at = offline(&dictionary).installed_at().expect("a date");
    assert!(installed_at.elapsed().unwrap() < Duration::from_secs(60));
    assert_eq!(dictionary.language().as_deref(), Some("English"));
    let partial = offline(&dictionary).partial_path();
    assert!(partial.starts_with(dir.path().join("WordNet")));
    std::fs::write(&partial, b"some bytes").unwrap();
    offline(&dictionary).remove().unwrap();
    assert!(offline(&dictionary).installed_at().is_none());
    assert!(!dictionary.available());
    assert!(dictionary.entry("give").is_none());
    assert!(dictionary.look_up("give", 1).is_none());
    assert!(!dir.path().join("WordNet").exists());
    offline(&dictionary).install(&mut &fixture()[..]).unwrap();
    assert_eq!(entry(&dictionary, "give").headword, "give");
}

#[test]
fn an_index_of_another_format_version_is_not_available() {
    let (dir, dictionary) = installed();
    drop(dictionary);
    let file = dir.path().join("WordNet/wordnet.db");
    let db = rusqlite::Connection::open(&file).unwrap();
    db.execute("UPDATE meta SET value = '0' WHERE name = 'format'", [])
        .unwrap();
    drop(db);
    assert!(!WordNet::new(dir.path()).available());
}

#[test]
fn the_credit_names_the_licence_and_the_source() {
    let (_dir, dictionary) = installed();
    let credit = dictionary.attribution().expect("a credit");
    assert_eq!(credit.licence, "CC BY 4.0");
    assert_eq!(
        credit.licence_url,
        "https://creativecommons.org/licenses/by/4.0/"
    );
    assert_eq!(credit.source_url, "https://en-word.net/");
    assert!(
        credit.text.contains("Open English WordNet"),
        "{}",
        credit.text
    );
    assert!(credit.text.contains("Princeton WordNet"), "{}", credit.text);
    assert!(!credit.text.contains("ShareAlike"), "{}", credit.text);
}

/// The WordNet License asks that its notice goes with each copy of the database: the install
/// writes its text beside the index, the credit names the file, and the removal takes it.
#[test]
fn the_install_keeps_the_wordnet_license_beside_the_index() {
    let (dir, dictionary) = installed();
    let notice = dictionary
        .attribution()
        .and_then(|credit| credit.notice)
        .expect("the licence text");
    assert_eq!(notice.name, "WordNet License");
    assert_eq!(notice.path, dir.path().join("WordNet/WNDB_License.txt"));
    let text = std::fs::read_to_string(&notice.path).unwrap();
    assert_eq!(text, NOTICE);
    assert!(text.contains("WordNet 3.1 Copyright 2011 by Princeton University"));
    assert!(text.contains("Open English Wordnet 2026 Copyright 2026"));
    offline(&dictionary).remove().unwrap();
    assert!(!notice.path.exists());
    assert!(dictionary.attribution().unwrap().notice.is_none());
}

/// An installed index of `count` made-up words, `word0` to `word{count - 1}`.
fn index_of(count: usize) -> (tempfile::TempDir, WordNet) {
    let mut entries = String::new();
    let mut synsets = String::new();
    for n in 0..count {
        entries.push_str(&format!(
            "<LexicalEntry id=\"w{n}\"><Lemma writtenForm=\"word{n}\" partOfSpeech=\"n\"><Pronunciation>wɜːd</Pronunciation></Lemma><Sense id=\"w{n}-1\" synset=\"s{n}\"/></LexicalEntry>\n"
        ));
        synsets.push_str(&format!(
            "<Synset id=\"s{n}\"><Definition>the made-up word number {n}</Definition><Example>a word{n} here</Example></Synset>\n"
        ));
    }
    let fixture = String::from_utf8(fixture()).unwrap();
    let data = fixture.replacen(
        "    <Synset id=\"test-box-1-n\"",
        &format!("{entries}{synsets}    <Synset id=\"test-box-1-n\""),
        1,
    );
    let dir = tempfile::tempdir().unwrap();
    let dictionary = WordNet::new(dir.path());
    offline(&dictionary)
        .install(&mut &gzip(data.as_bytes())[..])
        .unwrap();
    (dir, dictionary)
}

/// The index answers a lookup without reading the whole file: a lookup in an index of
/// 60,000 words takes about the CPU time of a lookup in an index of 1,500 words. A read
/// of the whole file takes 40 times as long in the large index. The two sizes are
/// measured in turn, 3 times, and the least time of each counts: the load of the server
/// changes both alike. In a work container, the 4 lookups took 4.2 ms in both sizes
/// (2026-12-18).
#[test]
fn a_lookup_in_a_large_index_takes_a_few_milliseconds() {
    let (_small_dir, small) = index_of(1_500);
    let (_large_dir, large) = index_of(60_000);
    let paragraph = "In the end she gave up and went home with word1234 and word77.";
    let positions: Vec<usize> = ["end", "gave", "word1234", "word77"]
        .iter()
        .map(|word| paragraph[..paragraph.find(word).unwrap()].chars().count())
        .collect();
    let lookups = |dictionary: &WordNet| {
        ryn_test_rules::cpu::per_run(|| {
            for &position in &positions {
                assert!(dictionary.look_up(paragraph, position).is_some());
            }
        })
    };
    let (mut in_small, mut in_large) = (Duration::MAX, Duration::MAX);
    for _ in 0..3 {
        in_small = in_small.min(lookups(&small));
        in_large = in_large.min(lookups(&large));
    }
    eprintln!("the 4 lookups: {in_large:?} in the large index, {in_small:?} in the small one");
    assert_eq!(
        entry(&large, "word59999").parts[0].senses[0].text,
        "the made-up word number 59999"
    );
    assert!(
        in_large < in_small * 4,
        "the lookups took {in_large:?} in the large index and {in_small:?} in the small one"
    );
}

#[test]
fn an_install_does_not_make_the_folder_of_the_dictionaries_again() {
    let dir = tempfile::tempdir().unwrap();
    let gone = dir.path().join("Dictionaries");
    let dictionary = WordNet::new(&gone);
    let error = offline(&dictionary)
        .install(&mut &fixture()[..])
        .unwrap_err();
    assert_eq!(error, ryn_api::fault::Fault::FolderGone.message());
    assert!(!gone.exists());
    assert!(!dictionary.available());
}
