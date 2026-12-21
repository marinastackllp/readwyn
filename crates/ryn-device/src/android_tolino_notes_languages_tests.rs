//! The entries of `notes.txt` in each language and firmware form of [`LANGUAGES`]. The
//! lines follow the private note `tolino.md`: a highlight on pages 12 to 13, a note on page
//! 12 with the note text `Text`, a bookmark on page 7 with the name `Page`, and the sample
//! dates 2014-03-05 22:43 and 2014-12-01 9:05.

use super::*;

const SEPARATOR: &str = "-----------------------------------";

fn local(year: i16, month: i8, day: i8, hour: i8, minute: i8) -> Timestamp {
    let zoned = jiff::civil::date(year, month, day)
        .at(hour, minute, 0, 0)
        .to_zoned(jiff::tz::TimeZone::system())
        .unwrap();
    Timestamp(zoned.timestamp().as_millisecond())
}

/// The example lines of one language: the line of facts of a highlight, of a note, and of a
/// bookmark, the date line of 2014-03-05 22:43 with the added phrase, and the date line of
/// 2014-12-01 9:05 with the changed phrase.
struct Example {
    name: &'static str,
    highlight: &'static str,
    note: &'static str,
    bookmark: &'static str,
    added: &'static str,
    changed: &'static str,
}

const EXAMPLES: &[Example] = &[
    Example {
        name: "English",
        highlight: "Highlight\u{a0}on page\u{a0}12-13: ",
        note: "Note\u{a0}on page\u{a0}12: Text",
        bookmark: "Bookmark\u{a0}on page\u{a0}7: \"Page\"",
        added: "Added on\u{a0}03/05/2014 | 22:43",
        changed: "Changed on\u{a0}12/01/2014 | 9:05",
    },
    Example {
        name: "German",
        highlight: "Markierung\u{a0}auf Seite\u{a0}12-13: ",
        note: "Notiz\u{a0}auf Seite\u{a0}12: Text",
        bookmark: "Lesezeichen\u{a0}auf Seite\u{a0}7: \"Page\"",
        added: "Hinzugefügt am\u{a0}05.03.2014 | 22:43",
        changed: "Geändert am\u{a0}01.12.2014 | 9:05",
    },
    Example {
        name: "French",
        highlight: "Surlignement\u{a0}en page\u{a0}12-13: ",
        note: "Note\u{a0}en page\u{a0}12: Text",
        bookmark: "Signet\u{a0}en page\u{a0}7: \"Page\"",
        added: "Ajouté le\u{a0}05.03.2014 | 22:43",
        changed: "Modifié le\u{a0}01.12.2014 | 9:05",
    },
    Example {
        name: "Spanish",
        highlight: "Selección\u{a0}en la página\u{a0}12-13: ",
        note: "Nota\u{a0}en la página\u{a0}12: Text",
        bookmark: "Marcadores\u{a0}en la página\u{a0}7: \"Page\"",
        added: "Agregado el\u{a0}05.03.2014 | 22:43",
        changed: "Modificado el\u{a0}01.12.2014 | 9:05",
    },
    Example {
        name: "Italian, 1.6.0 to 1.7.2",
        highlight: "Contrassegno\u{a0}a pagina\u{a0}12-13: ",
        note: "Appunto\u{a0}a pagina\u{a0}12: Text",
        bookmark: "Segnalibro\u{a0}a pagina\u{a0}7: \"Page\"",
        added: "Aggiunto il\u{a0}05.03.2014 | 22:43",
        changed: "Modificato il\u{a0}01.12.2014 | 9:05",
    },
    Example {
        name: "Italian, from 1.8.0",
        highlight: "Evidenziazione\u{a0}a pagina\u{a0}12-13: ",
        note: "Nota\u{a0}a pagina\u{a0}12: Text",
        bookmark: "Segnalibro\u{a0}a pagina\u{a0}7: \"Page\"",
        added: "Aggiunto il\u{a0}05.03.2014 | 22:43",
        changed: "Modificato il\u{a0}01.12.2014 | 9:05",
    },
    Example {
        name: "Dutch",
        highlight: "Markering\u{a0}op pagina\u{a0}12-13: ",
        note: "Notitie\u{a0}op pagina\u{a0}12: Text",
        bookmark: "Bladwijzer\u{a0}op pagina\u{a0}7: \"Page\"",
        added: "Toegevoegd op\u{a0}05/03/2014 | 22:43",
        changed: "Gewijzigd op\u{a0}01/12/2014 | 9:05",
    },
    Example {
        name: "Dutch (Belgium), 1.6.0 to 1.7.2",
        highlight: "Markeringop pagina12-13: ",
        note: "Notitieop pagina12: Text",
        bookmark: "Bladwijzerop pagina7: \"Page\"",
        added: "Toegevoegd aan05/03/2014 \u{2014} 22:43",
        changed: "Gewijzigd op01/12/2014 \u{2014} 9:05",
    },
    Example {
        name: "Dutch (Belgium), 1.8.0 to 13.2.1",
        highlight: "Markering\u{a0}op pagina\u{a0}12-13: ",
        note: "Notitie\u{a0}op pagina\u{a0}12: Text",
        bookmark: "Bladwijzer\u{a0}op pagina\u{a0}7: \"Page\"",
        added: "Toegevoegd op\u{a0}05/03/2014 \u{2014} 22:43",
        changed: "Gewijzigd op\u{a0}01/12/2014 \u{2014} 9:05",
    },
];

/// The entries of one write each: the lines, an empty line, the separator, and the extra
/// line end.
fn file(entries: &[&[&str]]) -> String {
    entries
        .iter()
        .map(|lines| format!("{}\n\n{SEPARATOR}\n\n", lines.join("\n")))
        .collect()
}

#[test]
fn each_row_of_the_table_has_an_example_of_the_specification() {
    let rows: Vec<&str> = words::LANGUAGES.iter().map(|l| l.name).collect();
    let examples: Vec<&str> = EXAMPLES.iter().map(|e| e.name).collect();
    assert_eq!(rows, examples);
}

#[test]
fn each_language_gives_the_kind_the_pages_the_note_the_name_and_the_date() {
    for example in EXAMPLES {
        let name = example.name;
        let notes = parse(&file(&[
            &[
                "Title (Author)",
                example.highlight,
                "\"Marked text\"",
                example.added,
            ],
            &[
                "Title (Author)",
                example.note,
                "\"Other text\"",
                example.added,
            ],
            &["Title (Author)", example.bookmark, example.added],
        ]));
        assert_eq!(notes.unknown, 0, "{name}: {notes:?}");
        let [highlight, note, bookmark] = notes.entries.as_slice() else {
            panic!("{name}: three entries: {notes:?}");
        };
        let added = local(2014, 3, 5, 22, 43);
        assert_eq!(highlight.kind, EntryKind::Highlight, "{name}");
        assert_eq!(highlight.pages, Some((12, 13)), "{name}");
        assert_eq!(highlight.note, None, "{name}");
        assert_eq!(highlight.marked, "Marked text", "{name}");
        assert_eq!(highlight.added, added, "{name}");
        assert_eq!(note.kind, EntryKind::Note, "{name}");
        assert_eq!(note.pages, Some((12, 12)), "{name}");
        assert_eq!(note.note.as_deref(), Some("Text"), "{name}");
        assert_eq!(note.marked, "Other text", "{name}");
        assert_eq!(bookmark.kind, EntryKind::Bookmark, "{name}");
        assert_eq!(bookmark.pages, Some((7, 7)), "{name}");
        assert_eq!(bookmark.marked, "Page", "{name}");
        assert_eq!(bookmark.added, added, "{name}");
    }
}

#[test]
fn each_language_reads_the_changed_phrase_of_a_saved_change() {
    for example in EXAMPLES {
        let name = example.name;
        let notes = parse(&file(&[
            &[
                "Title (Author)",
                example.highlight,
                "\"Marked text\"",
                example.added,
            ],
            &[
                "Title (Author)",
                &example.note.replace("12: ", "12-13: "),
                "\"Marked text\"",
                example.changed,
            ],
        ]));
        assert_eq!(notes.unknown, 0, "{name}: {notes:?}");
        let [entry] = notes.entries.as_slice() else {
            panic!("{name}: one highlight: {notes:?}");
        };
        assert_eq!(entry.kind, EntryKind::Note, "{name}");
        assert_eq!(entry.note.as_deref(), Some("Text"), "{name}");
        assert_eq!(entry.added, local(2014, 3, 5, 22, 43), "{name}");
        assert_eq!(entry.modified, local(2014, 12, 1, 9, 5), "{name}");
    }
}

#[test]
fn each_language_reads_a_line_of_facts_without_a_page_part() {
    for example in EXAMPLES {
        let name = example.name;
        // The kind word is the line of facts up to its page phrase.
        let row = words::LANGUAGES.iter().find(|l| l.name == name).unwrap();
        let highlight = example.highlight.split(row.page).next().unwrap();
        let note = example.note.split(row.page).next().unwrap();
        let bookmark = example.bookmark.split(row.page).next().unwrap();
        let notes = parse(&file(&[
            &["Title (Author)", highlight, "\"Marked\"", example.added],
            &[
                "Title (Author)",
                &format!("{note}Text"),
                "\"Other\"",
                example.added,
            ],
            &[
                "Title (Author)",
                &format!("{bookmark}\"Page\""),
                example.added,
            ],
        ]));
        assert_eq!(notes.unknown, 0, "{name}: {notes:?}");
        let [highlight, note, bookmark] = notes.entries.as_slice() else {
            panic!("{name}: three entries: {notes:?}");
        };
        assert_eq!(
            (highlight.kind, highlight.pages),
            (EntryKind::Highlight, None),
            "{name}"
        );
        assert_eq!(note.kind, EntryKind::Note, "{name}");
        assert_eq!(note.note.as_deref(), Some("Text"), "{name}");
        assert_eq!(
            (bookmark.kind, bookmark.marked.as_str()),
            (EntryKind::Bookmark, "Page"),
            "{name}"
        );
    }
}

#[test]
fn english_has_the_month_first_and_dutch_the_day_first() {
    let english = parse(&file(&[&[
        "Title",
        "Highlight",
        "\"x\"",
        "Added on\u{a0}12/01/2014 | 9:05",
    ]]));
    assert_eq!(english.entries[0].added, local(2014, 12, 1, 9, 5));
    let dutch = parse(&file(&[&[
        "Title",
        "Markering",
        "\"x\"",
        "Toegevoegd op\u{a0}12/01/2014 | 9:05",
    ]]));
    assert_eq!(dutch.entries[0].added, local(2014, 1, 12, 9, 5));
    // Dutch (Belgium) has an em dash between the date and the time.
    let belgian = parse(&file(&[&[
        "Title",
        "Markering",
        "\"x\"",
        "Toegevoegd op\u{a0}12/01/2014 \u{2014} 9:05",
    ]]));
    assert_eq!(belgian.entries[0].added, local(2014, 1, 12, 9, 5));
}

#[test]
fn one_file_holds_entries_in_several_languages() {
    // The device writes the words of the language of the time of each entry.
    let [english, german, belgian] = [&EXAMPLES[0], &EXAMPLES[1], &EXAMPLES[7]];
    let notes = parse(&file(&[
        &[
            "Title (Author)",
            english.highlight,
            "\"One\"",
            english.added,
        ],
        &["Title (Author)", german.highlight, "\"Two\"", german.added],
        &["Title (Author)", belgian.note, "\"Three\"", belgian.added],
    ]));
    assert_eq!(notes.unknown, 0, "{notes:?}");
    let marked: Vec<&str> = notes.entries.iter().map(|e| e.marked.as_str()).collect();
    assert_eq!(marked, ["One", "Two", "Three"]);
    assert!(
        notes
            .entries
            .iter()
            .all(|e| e.added == local(2014, 3, 5, 22, 43))
    );
}

#[test]
fn a_phrase_without_the_form_of_its_row_reads_no_date() {
    // Dutch (Belgium) of 1.6.0 to 1.7.2 has no space after its phrase, and the other
    // rows have a no-break space: an ordinary space, or a date of another form, is no row.
    for line in [
        "Added on 03/05/2014 | 22:43",
        "Added on\u{a0}03/05/2014 \u{2014} 22:43",
        "Added on\u{a0}3/5/2014 | 22:43",
        "Added on\u{a0}03/05/14 | 22:43",
        "Added on\u{a0}03/05/2014 | 10:43 PM",
        "Hinzugefügt am\u{a0}05/03/2014 | 22:43",
        "Toegevoegd aan\u{a0}05/03/2014 \u{2014} 22:43",
    ] {
        let notes = parse(&file(&[&["Title", "Highlight", "\"x\"", line]]));
        assert_eq!(notes.unknown, 1, "{line}: {notes:?}");
    }
}
