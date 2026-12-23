use super::*;

struct Fake {
    name: &'static str,
    words: &'static [&'static str],
    available: bool,
}

impl Dictionary for Fake {
    fn name(&self) -> &str {
        self.name
    }

    fn look_up(&self, paragraph: &str, position: usize) -> Option<Lookup> {
        let chars: Vec<char> = paragraph.chars().collect();
        if !chars.get(position)?.is_alphabetic() {
            return None;
        }
        let start = (0..=position)
            .rev()
            .take_while(|&i| chars[i].is_alphabetic())
            .last()?;
        let end = (position..chars.len())
            .take_while(|&i| chars[i].is_alphabetic())
            .last()?
            + 1;
        let text: String = chars[start..end].iter().collect();
        Some(Lookup {
            source: self.name.into(),
            readings: vec![Reading {
                entry: self.entry(&text),
                text,
                start: start as u32,
                end: end as u32,
                ..Reading::default()
            }],
            ..Lookup::default()
        })
    }

    fn entry(&self, term: &str) -> Option<Entry> {
        self.words
            .contains(&term.to_lowercase().as_str())
            .then(|| Entry {
                headword: term.to_lowercase(),
                source: self.name.into(),
                ..Entry::default()
            })
    }

    fn available(&self) -> bool {
        self.available
    }
}

fn dictionaries() -> Dictionaries {
    Dictionaries::new(vec![
        Arc::new(Fake {
            name: "macOS Dictionary",
            words: &["forlorn"],
            available: true,
        }),
        Arc::new(Fake {
            name: "Downloaded",
            words: &["forlorn", "casaubon"],
            available: true,
        }),
        Arc::new(Fake {
            name: "Not on this Mac",
            words: &["forlorn", "casaubon", "dorothea"],
            available: false,
        }),
    ])
}

fn order(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| n.to_string()).collect()
}

#[test]
fn the_order_of_the_user_comes_first_then_the_order_of_the_code() {
    let d = dictionaries();
    assert_eq!(d.names(), ["macOS Dictionary", "Downloaded"]);
    assert_eq!(d.default_name().as_deref(), Some("macOS Dictionary"));
    let all = |d: &Dictionaries| {
        d.all()
            .iter()
            .map(|d| d.name().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        all(&d),
        ["macOS Dictionary", "Downloaded", "Not on this Mac"]
    );
    let ordered = d.in_order(&order(&["Not on this Mac", "Gone", "Downloaded"]));
    assert_eq!(
        all(&ordered),
        ["Not on this Mac", "Downloaded", "macOS Dictionary"]
    );
    assert_eq!(ordered.default_name().as_deref(), Some("Downloaded"));
    assert_eq!(ordered.names(), ["Downloaded", "macOS Dictionary"]);
    assert_eq!(Dictionaries::default().default_name(), None);
    assert!(d.get("Not on this Mac").is_some());
    assert!(d.get("Gone").is_none());
}

#[test]
fn a_lookup_opens_on_the_first_dictionary_in_the_order_that_has_the_word() {
    let d = dictionaries();
    let text = "the forlorn Casaubon and Dorothea";
    let lookup = d.look_up(text, 5).unwrap();
    assert_eq!(lookup.source, "macOS Dictionary");
    assert_eq!(lookup.sources, ["macOS Dictionary", "Downloaded"]);
    let lookup = d.look_up(text, 14).unwrap();
    assert_eq!(lookup.source, "Downloaded");
    assert_eq!(lookup.sources, ["Downloaded", "macOS Dictionary"]);
    assert!(lookup.readings[0].entry.is_some());
    let lookup = d.look_up(text, 26).unwrap();
    assert_eq!(lookup.source, "macOS Dictionary");
    assert!(lookup.readings[0].entry.is_none());
    assert_eq!(d.look_up(text, 3), None);
    let ordered = d.in_order(&order(&["Downloaded"]));
    assert_eq!(ordered.look_up(text, 5).unwrap().source, "Downloaded");
}

#[test]
fn without_a_ready_dictionary_a_lookup_has_the_word_and_no_source() {
    let none = Dictionaries::new(vec![Arc::new(Fake {
        name: "Open English WordNet",
        words: &["forlorn"],
        available: false,
    })]);
    let text = "the forlorn Casaubon";
    let lookup = none.look_up(text, 6).expect("the word");
    assert!(lookup.no_dictionary());
    assert_eq!(lookup.source, "");
    assert!(lookup.sources.is_empty());
    assert_eq!(lookup.readings.len(), 1);
    let reading = &lookup.readings[0];
    assert_eq!(
        (reading.text.as_str(), reading.start, reading.end),
        ("forlorn", 4, 11)
    );
    assert_eq!(reading.entry, None);
    assert_eq!(none.look_up(text, 3), None, "not on a word");
    assert!(
        Dictionaries::default()
            .look_up(text, 6)
            .unwrap()
            .no_dictionary()
    );
    assert_eq!(none.look_up_in(text, 6, "Open English WordNet"), None);
    assert!(!dictionaries().look_up(text, 6).unwrap().no_dictionary());
}

#[test]
fn a_word_with_combining_accents_is_one_word() {
    for (text, position, word) in [
        ("a nai\u{308}ve plan", 3, "nai\u{308}ve"),
        ("a nai\u{308}ve plan", 6, "nai\u{308}ve"),
        ("her re\u{301}sume\u{301} is", 4, "re\u{301}sume\u{301}"),
    ] {
        let lookup = Dictionaries::default()
            .look_up(text, position)
            .expect("the word");
        let start = text.chars().take_while(|c| *c != ' ').count() as u32 + 1;
        let reading = &lookup.readings[0];
        assert_eq!(
            (reading.text.as_str(), reading.start, reading.end),
            (word, start, start + word.chars().count() as u32)
        );
    }
}

#[test]
fn a_pick_in_the_lookup_shows_that_dictionary() {
    let d = dictionaries();
    let text = "the forlorn Casaubon";
    let picked = d.look_up_in(text, 14, "macOS Dictionary").unwrap();
    assert_eq!(picked.source, "macOS Dictionary");
    assert_eq!(picked.sources, ["macOS Dictionary", "Downloaded"]);
    assert!(picked.readings[0].entry.is_none());
    assert_eq!(d.look_up_in(text, 14, "Not on this Mac"), None);
}

#[test]
fn a_saved_term_gets_the_entry_of_the_first_dictionary_that_has_it() {
    let d = dictionaries();
    assert_eq!(d.entry("forlorn").unwrap().source, "macOS Dictionary");
    let ordered = d.in_order(&order(&["Downloaded"]));
    assert_eq!(ordered.entry("forlorn").unwrap().source, "Downloaded");
    assert_eq!(d.entry("Casaubon").unwrap().source, "Downloaded");
    assert_eq!(d.entry("Dorothea"), None);
}
