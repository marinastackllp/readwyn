//! The sample dictionary entries of the capture screens: the lookup and My Words.

use super::*;

fn sense(number: u32, label: Option<&str>, text: &str, example: &str) -> Sense {
    Sense {
        number: Some(number),
        label: label.map(str::to_owned),
        text: text.into(),
        example: Some(example.into()),
        subsenses: Vec::new(),
    }
}

fn part(name: &str, senses: Vec<Sense>) -> PartOfSpeech {
    PartOfSpeech {
        name: name.into(),
        label: None,
        senses,
    }
}

/// The dictionary of the sample entries: on every system other than macOS, Open English WordNet is the
/// only dictionary.
pub(crate) const SOURCE: &str = if ryn_api::system::MAC {
    "macOS Dictionary"
} else {
    "Open English WordNet"
};

fn forlorn() -> Entry {
    Entry {
        headword: "forlorn".into(),
        pronunciation: Some("fəˈlɔːn".into()),
        parts: vec![part(
            "adjective",
            vec![
                sense(
                    1,
                    None,
                    "sad and alone, as if left behind",
                    "a forlorn figure on the empty platform",
                ),
                sense(
                    2,
                    Some("(of a hope or an attempt)"),
                    "unlikely to succeed",
                    "a forlorn effort to win them back",
                ),
            ],
        )],
        // A Open English WordNet entry has no phrases (`LinuxNotebookWordsOpen.dc.html`).
        phrases: if ryn_api::system::MAC {
            vec![Phrase {
                term: "forlorn hope".into(),
                pronunciation: None,
                parts: vec![PartOfSpeech {
                    name: String::new(),
                    label: None,
                    senses: vec![Sense {
                        text: "a faint hope that is unlikely to come true".into(),
                        ..Sense::default()
                    }],
                }],
                origin: None,
            }]
        } else {
            Vec::new()
        },
        derivatives: vec![
            Derivative {
                word: "forlornly".into(),
                part_of_speech: "adverb".into(),
            },
            Derivative {
                word: "forlornness".into(),
                part_of_speech: "noun".into(),
            },
        ],
        origin: Some(
            "Old English forloren ‘lost, abandoned’, the past participle of a verb meaning ‘lose’."
                .into(),
        ),
        source: SOURCE.into(),
        ..Entry::default()
    }
}

fn give() -> (Entry, Entry) {
    let give = Entry {
        headword: "give".into(),
        pronunciation: Some("ɡɪv".into()),
        parts: vec![
            part(
                "verb",
                vec![
                    sense(
                        1,
                        Some("[with two objects]"),
                        "hand something to someone to keep",
                        "she gave him a book",
                    ),
                    sense(
                        2,
                        Some("[no object]"),
                        "bend or break under pressure",
                        "the old floor gave under his weight",
                    ),
                ],
            ),
            part(
                "noun",
                vec![sense(
                    1,
                    None,
                    "the ability to bend or stretch",
                    "the rope has a little give",
                )],
            ),
        ],
        origin: Some("Old English giefan, of Germanic origin.".into()),
        source: SOURCE.into(),
        ..Entry::default()
    };
    let give_up = Entry {
        headword: "give up".into(),
        parts: vec![part(
            "phrasal verb",
            vec![
                sense(
                    1,
                    None,
                    "stop trying; accept defeat",
                    "she refused to give up",
                ),
                sense(
                    2,
                    Some("give up on"),
                    "stop hoping that someone will change or succeed",
                    "her friends had given up on him",
                ),
                sense(
                    3,
                    Some("[with object]"),
                    "stop doing or having something",
                    "he gave up the house in town",
                ),
            ],
        )],
        parent: Some(Box::new(give.clone())),
        source: SOURCE.into(),
        ..Entry::default()
    };
    (give, give_up)
}

pub(crate) fn design_lookup(paragraph: &str, position: u32) -> Option<Lookup> {
    let chars: Vec<char> = paragraph.chars().collect();
    let position = position as usize;
    if !chars.get(position)?.is_alphanumeric() {
        return None;
    }
    let mut start = position;
    while start > 0 && chars[start - 1].is_alphanumeric() {
        start -= 1;
    }
    let mut end = position;
    while end < chars.len() && chars[end].is_alphanumeric() {
        end += 1;
    }
    let word: String = chars[start..end].iter().collect();
    let reading = |text: &str, start: usize, entry: Option<Entry>| Reading {
        text: text.into(),
        start: start as u32,
        end: (start + text.chars().count()) as u32,
        entry,
        // The preview saved "forlornness" to My Words.
        saved: text == "forlornness",
    };
    let readings = match word.as_str() {
        "forlornness" => vec![reading("forlornness", start, Some(forlorn()))],
        "gave" => {
            let (give, give_up) = give();
            vec![
                reading("gave up", start, Some(give_up)),
                reading("gave", start, Some(give)),
            ]
        }
        "Casaubon" => vec![reading("Casaubon", start, None)],
        // The phrase of `LinuxReaderLookup.dc.html` and `LinuxLookupDownload.dc.html`.
        "find" => vec![reading(FIND_THEIR_FEET, start, None)],
        _ => return None,
    };
    Some(Lookup {
        source: SOURCE.into(),
        sources: vec![SOURCE.into()],
        readings,
    })
}

pub(crate) const LONG_SOURCE: &str = "The New Oxford American Dictionary, Third Edition, Thesaurus";

pub(crate) fn stress_lookup(screen: &str, lookup: &mut Lookup) {
    match screen {
        "lookup-cjk" => {
            let senses = [
                "在某些沉闷孤寂的状态下多萝西娅一生都会看到圣彼得大教堂的广阔巨大的青铜华盖和先知们姿态与衣着中激动的意图",
                "参见https://example.com/dictionary/entries/forlornness/senses/with-a-very-long-path-and-no-spaces-at-all",
            ];
            for reading in &mut lookup.readings {
                if let Some(entry) = &mut reading.entry {
                    for part in &mut entry.parts {
                        for (sense, text) in part.senses.iter_mut().zip(senses) {
                            sense.text = text.into();
                            sense.example = Some("孤零零的身影站在空荡荡的站台上".into());
                        }
                    }
                }
            }
        }
        "lookup-source-long" => {
            lookup.source = LONG_SOURCE.into();
            lookup.sources = vec![LONG_SOURCE.into(), SOURCE.into()];
        }
        _ => {}
    }
}

fn words_entry(headword: &str) -> Option<Entry> {
    let mut entry = Entry {
        headword: headword.into(),
        source: SOURCE.into(),
        ..Entry::default()
    };
    let plain = |text: &str| Sense {
        text: text.into(),
        ..Sense::default()
    };
    match headword {
        "find one’s feet" => {
            entry.parts = vec![part(
                "phrase",
                vec![plain(
                    "To become able to manage by yourself in a new place or situation",
                )],
            )];
        }
        "perfunctory" => {
            entry.pronunciation = Some("pəˈfʌŋkt(ə)ri".into());
            entry.parts = vec![part(
                "adjective",
                vec![
                    sense(
                        1,
                        None,
                        "Done only because it has to be done, with little care or interest",
                        "He gave the room a perfunctory glance and left.",
                    ),
                    Sense {
                        number: Some(2),
                        ..plain("Of a person: acting without real effort or feeling")
                    },
                ],
            )];
            entry.derivatives = vec![
                Derivative {
                    word: "perfunctorily".into(),
                    part_of_speech: "adverb".into(),
                },
                Derivative {
                    word: "perfunctoriness".into(),
                    part_of_speech: "noun".into(),
                },
            ];
        }
        "forlorn" => {
            entry.pronunciation = Some("fəˈlɔːn".into());
            entry.parts = vec![part(
                "adjective",
                vec![
                    sense(
                        1,
                        None,
                        "Sad and lonely, as if left alone or forgotten; of a place, empty and neglected",
                        "a forlorn figure waiting on the empty platform",
                    ),
                    sense(
                        2,
                        Some("(of a hope or a plan)"),
                        "very unlikely to succeed",
                        "a forlorn attempt to win them back",
                    ),
                ],
            )];
            entry.derivatives = vec![
                Derivative {
                    word: "forlornly".into(),
                    part_of_speech: "adverb".into(),
                },
                Derivative {
                    word: "forlornness".into(),
                    part_of_speech: "noun".into(),
                },
            ];
        }
        "liminal" => {
            entry.pronunciation = Some("ˈlɪmɪn(ə)l".into());
            entry.parts = vec![part(
                "adjective",
                vec![plain(
                    "At or on both sides of a boundary or threshold; in between two states",
                )],
            )];
        }
        _ => return None,
    }
    Some(entry)
}

/// The Words view of `NotebookWords.dc.html`: 32 words in four books, of which the board
/// shows the newest five groups. "vellichor" has no entry.
pub(crate) fn design_words(empty: bool) -> MyWords {
    if empty {
        return MyWords::default();
    }
    let library = LibraryId("design".into());
    let book_of = |title: &str| {
        let id = BOOKS.iter().position(|b| b.0 == title).unwrap() as u64 + 1;
        WordBook {
            library: library.clone(),
            book: BookId(id),
        }
    };
    let term = |text: &str, title: &str, saved_at: Timestamp| SavedWord {
        term: text.into(),
        book: Some(book_of(title)),
        book_title: Some(title.into()),
        saved_at,
    };
    let date = |date: &str| Timestamp::parse_rfc3339(&format!("{date}T10:00:00Z")).unwrap();
    let group = |headword: &str, terms: Vec<SavedWord>| WordGroup {
        headword: headword.into(),
        entry: words_entry(headword),
        terms,
    };
    let books = [
        ("Middlemarch", 11),
        ("Klara and the Sun", 4),
        ("Piranesi", 9),
        ("The Remains of the Day", 8),
    ]
    .into_iter()
    .map(|(title, words)| WordBookInfo {
        book: book_of(title),
        title: title.into(),
        thumb_path: cover_of(title),
        words,
    })
    .collect();
    MyWords {
        groups: vec![
            group(
                "find one’s feet",
                vec![term("find their feet", "Middlemarch", Timestamp::now())],
            ),
            group(
                "perfunctory",
                vec![
                    term("Perfunctory", "Klara and the Sun", date("2026-10-09")),
                    term(
                        "perfunctorily",
                        "The Remains of the Day",
                        date("2026-09-02"),
                    ),
                ],
            ),
            group(
                "forlorn",
                vec![term("forlornness", "Middlemarch", date("2026-10-16"))],
            ),
            group(
                "liminal",
                vec![term("liminal", "Piranesi", date("2026-09-28"))],
            ),
            group(
                "vellichor",
                vec![term("vellichor", "Piranesi", date("2026-09-14"))],
            ),
        ],
        books,
        total: 32,
    }
}

pub(crate) fn offset_of(screen: &str, word: &str) -> u32 {
    let chapter = chapter_for(screen);
    chapter
        .blocks
        .iter()
        .find_map(|block| match block {
            RenderBlock::Text(text) => text.inlines.iter().find_map(|inline| match inline {
                Inline::Text(run) => run
                    .text
                    .find(word)
                    .map(|at| run.start + run.text[..at].chars().count() as u32),
                Inline::LineBreak => None,
            }),
            _ => None,
        })
        .expect("the word is in the chapter")
}

/// The offset of `word` in the paragraph `block` of `chapter`.
pub(crate) fn round_offset(chapter: &RenderChapter, block: usize, word: &str) -> u32 {
    match &chapter.blocks[block] {
        RenderBlock::Text(text) => text
            .inlines
            .iter()
            .find_map(|inline| match inline {
                Inline::Text(run) => run
                    .text
                    .find(word)
                    .map(|at| run.start + run.text[..at].chars().count() as u32),
                Inline::LineBreak => None,
            })
            .expect("the word is in the paragraph"),
        _ => panic!("the paragraph {block} is text"),
    }
}
