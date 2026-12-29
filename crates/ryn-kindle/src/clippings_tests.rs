use super::*;

const RED_RISING: &str = "\u{feff}\u{feff}Red Rising (The Red Rising Trilogy, Book 1) (Pierce Brown)\r\n\
        - Your Highlight on page 44 | Location 661-662 | Added on Monday, September 28, 2026 1:03:31 AM\r\n\r\n\
        They make a show of stripping away the frysuit.\r\n==========\r\n\
        \u{feff}Red Rising (The Red Rising Trilogy, Book 1) (Pierce Brown)\r\n\
        - Your Note on page 43 | Location 648 | Added on Monday, September 28, 2026 1:04:36 AM\r\n\r\n\
        This is a test of a note\r\n==========\r\n\
        \u{feff}Red Rising (The Red Rising Trilogy, Book 1) (Pierce Brown)\r\n\
        - Your Highlight on page 43 | Location 648-648 | Added on Monday, September 28, 2026 1:04:36 AM\r\n\r\n\
        He does not speak to us.\r\n==========\r\n";

#[test]
fn each_clipping_has_its_book_kind_place_time_and_text() {
    let clips = parse(RED_RISING);
    assert_eq!(clips.len(), 3);
    let first = &clips[0];
    assert_eq!(first.title, "Red Rising (The Red Rising Trilogy, Book 1)");
    assert_eq!(first.author.as_deref(), Some("Pierce Brown"));
    assert_eq!(first.kind, ClipKind::Highlight);
    assert_eq!(first.page, Some(44));
    assert_eq!(first.location, Some((661, 662)));
    assert_eq!(
        first.text,
        "They make a show of stripping away the frysuit."
    );
    let local = jiff::civil::date(2026, 9, 28)
        .at(1, 3, 31, 0)
        .to_zoned(jiff::tz::TimeZone::system())
        .unwrap();
    assert_eq!(
        first.added,
        Some(Timestamp(local.timestamp().as_millisecond()))
    );
    assert_eq!(clips[1].kind, ClipKind::Note);
    assert_eq!(clips[1].location, Some((648, 648)));
}

#[test]
fn a_clipping_without_a_page_or_in_another_language_still_has_its_place() {
    let english = "Money (Martin, Felix)\n- Your Highlight on Location 509-510 | Added on Monday, January 4, 2016 9:19:21 AM\n\nThe problem\n==========\n";
    let clip = &parse(english)[0];
    assert_eq!((clip.page, clip.location), (None, Some((509, 510))));
    assert_eq!(author_name(clip.author.as_deref().unwrap()), "Felix Martin");
    let other = "Geld (Autor)\n- Ihre Markierung bei Position 10-12 | Hinzugefügt am Montag, 4. Januar 2016 09:19:21\n\nText\n==========\nGeld (Autor)\n- Ihre Notiz bei Position 12 | Hinzugefügt am Montag, 4. Januar 2016 09:20:00\n\nNotiz\n==========\n";
    let clips = parse(other);
    assert_eq!(clips[0].kind, ClipKind::Highlight);
    assert_eq!(clips[0].location, Some((10, 12)));
    let local = jiff::civil::date(2016, 1, 4)
        .at(9, 19, 21, 0)
        .to_zoned(jiff::tz::TimeZone::system())
        .unwrap();
    assert_eq!(
        clips[0].added,
        Some(Timestamp(local.timestamp().as_millisecond()))
    );
    assert_eq!(clips[1].kind, ClipKind::Note);
}

#[test]
fn a_later_form_of_a_highlight_replaces_the_older_and_notes_join_their_highlight() {
    let file = "Money (Felix Martin)\n- Your Highlight on Location 509-509 | Added on Monday, January 4, 2016 9:18:28 AM\n\nThe\n==========\n\
            Money (Felix Martin)\n- Your Highlight on Location 509-510 | Added on Monday, January 4, 2016 9:19:21 AM\n\nThe problem is that money\n==========\n\
            Money (Felix Martin)\n- Your Highlight on Location 509-509 | Added on Monday, January 4, 2016 9:20:00 AM\n\nsocial technology\n==========\n\
            Money (Felix Martin)\n- Your Note on Location 510 | Added on Monday, January 4, 2016 9:21:00 AM\n\nfirst\n==========\n\
            Money (Felix Martin)\n- Your Note on Location 510 | Added on Monday, January 4, 2016 9:22:00 AM\n\nsecond\n==========\n\
            Money (Felix Martin)\n- Your Note on Location 900 | Added on Monday, January 4, 2016 9:23:00 AM\n\nalone\n==========\n\
            Money (Felix Martin)\n- Your Bookmark on Location 12 | Added on Monday, January 4, 2016 9:24:00 AM\n\n\n==========\n\
            Money (Felix Martin)\n- Your Highlight on Location 600-601 | Added on Monday, January 4, 2016 9:25:00 AM\n\nEnd of the limit <You have reached the clipping limit for this item>\n==========\n\
            Money (Felix Martin)\n- Your Highlight on Location 700-701 | Added on Monday, January 4, 2016 9:26:00 AM\n\n <You have reached the clipping limit for this item>\n==========\n\
            Money (Felix Martin)\n- Your Highlight on Location 800-800\n\nthe spice\n==========\n\
            Money (Felix Martin)\n- Your Highlight on Location 800-800\n\nthe spice must flow\n==========\n";
    let clips = parse(file);
    let refs: Vec<&Clipping> = clips.iter().collect();
    let found = annotations("documents/Money_B00F1W0DAO.azw", &refs);
    let texts: Vec<&str> = found.iter().map(|a| a.text.as_str()).collect();
    assert_eq!(
        texts,
        [
            "The problem is that money",
            "social technology",
            "End of the limit",
            "the spice must flow"
        ]
    );
    assert_eq!(found[0].note.as_deref(), Some("second"));
    assert_eq!(found[0].position, "loc:509-510");
    assert_eq!(location_of(&found[0]), Some(509));
    assert!(found[0].modified > found[0].created);
    assert!(found[0].id.starts_with("kindle-") && found[0].id.ends_with("-loc509-509"));
    assert!(found[1].id.ends_with("-loc509-509-2"), "{}", found[1].id);
}

#[test]
fn a_clipping_title_goes_to_the_book_with_the_longest_name_it_names() {
    let clip = |title: &str| Clipping {
        title: title.into(),
        author: None,
        kind: ClipKind::Highlight,
        page: None,
        location: Some((1, 1)),
        added: None,
        text: "x".into(),
    };
    let clips = [
        clip("Dune Messiah"),
        clip("Dune"),
        clip("Red Rising (The Red Rising Trilogy, Book 1)"),
        clip("A Primer on Critical Mass: Identifying Inflection Points"),
        clip("Dunes of Arrakis"),
    ];
    let mut books = vec![
        NamedBook {
            path: "documents/Dune.kfx".to_owned(),
            names: vec!["Dune".to_owned()],
            authors: Vec::new(),
        },
        NamedBook {
            path: "documents/Dune Messiah.kfx".to_owned(),
            names: vec!["Dune Messiah".to_owned()],
            authors: Vec::new(),
        },
        NamedBook {
            path: "documents/Red Rising_ABC.azw".to_owned(),
            names: vec!["Red Rising".to_owned()],
            authors: Vec::new(),
        },
        NamedBook {
            path: "documents/A Primer_CD46.azw".to_owned(),
            names: vec!["A Primer on Critical Mass_ Identifying Inflection Points".to_owned()],
            authors: Vec::new(),
        },
    ];
    let expected = [
        ("documents/A Primer_CD46.azw", clips[3].title.as_str()),
        ("documents/Dune Messiah.kfx", "Dune Messiah"),
        ("documents/Dune.kfx", "Dune"),
        ("documents/Red Rising_ABC.azw", clips[2].title.as_str()),
    ];
    for order in ["the shorter name first", "the longer name first"] {
        let found = by_book(&clips, &books).found;
        let mut titles: Vec<(&str, &str)> = found
            .iter()
            .flat_map(|(path, clips)| clips.iter().map(|c| (&**path, c.title.as_str())))
            .collect();
        titles.sort_unstable();
        assert_eq!(titles, expected, "{order}");
        books.reverse();
    }
}

#[test]
fn two_full_names_with_a_comma_between_them_stay() {
    assert_eq!(
        author_name("Terry Pratchett, Neil Gaiman"),
        "Terry Pratchett, Neil Gaiman"
    );
}

fn notes_of(clippings: &[(&str, &str, &str, &str)]) -> Vec<(String, Option<String>)> {
    let file: String = clippings
        .iter()
        .map(|(kind, location, time, text)| {
            format!(
                "Dune (Frank Herbert)\n- Your {kind} on Location {location} | Added on {time}\n\n{text}\n==========\n"
            )
        })
        .collect();
    let clips = parse(&file);
    let refs: Vec<&Clipping> = clips.iter().collect();
    annotations("documents/Dune.kfx", &refs)
        .into_iter()
        .map(|a| (a.text, a.note))
        .collect()
}

#[test]
fn a_note_stays_with_its_highlight_when_a_later_highlight_ends_at_the_same_location() {
    let fear = (
        "Highlight",
        "100-105",
        "Monday, January 4, 2016 9:00:00 AM",
        "Fear is the mind-killer.",
    );
    let first_note = ("Note", "105", "Monday, January 4, 2016 9:01:00 AM", "N1");
    let face = (
        "Highlight",
        "105-105",
        "Monday, January 4, 2016 9:10:00 AM",
        "I will face my fear.",
    );
    let note = |text: &str| Some(text.to_owned());
    assert_eq!(
        notes_of(&[fear, first_note, face]),
        [(fear.3.to_owned(), note("N1")), (face.3.to_owned(), None)]
    );
    assert_eq!(
        notes_of(&[
            fear,
            first_note,
            face,
            ("Note", "105", "Monday, January 4, 2016 9:11:00 AM", "N2")
        ]),
        [
            (fear.3.to_owned(), note("N1")),
            (face.3.to_owned(), note("N2"))
        ]
    );
}

#[test]
fn a_note_stays_with_a_highlight_that_the_reader_extended_after_the_note() {
    let long = "Fear is the mind-killer. Fear is the little-death.";
    assert_eq!(
        notes_of(&[
            (
                "Highlight",
                "100-105",
                "Monday, January 4, 2016 9:00:00 AM",
                "Fear is the mind-killer."
            ),
            ("Note", "105", "Monday, January 4, 2016 9:01:00 AM", "N1"),
            (
                "Highlight",
                "105-105",
                "Monday, January 4, 2016 9:10:00 AM",
                "I will face my fear."
            ),
            (
                "Highlight",
                "100-107",
                "Monday, January 4, 2016 9:12:00 AM",
                long
            ),
        ]),
        [
            ("I will face my fear.".to_owned(), None),
            (long.to_owned(), Some("N1".to_owned()))
        ]
    );
}

#[test]
fn a_note_that_the_kindle_writes_before_its_highlight_goes_to_the_highlight_of_the_same_time() {
    assert_eq!(
        notes_of(&[
            (
                "Highlight",
                "100-105",
                "Monday, January 4, 2016 9:00:00 AM",
                "Fear is the mind-killer."
            ),
            ("Note", "105", "Monday, January 4, 2016 9:10:00 AM", "N2"),
            (
                "Highlight",
                "105-105",
                "Monday, January 4, 2016 9:10:00 AM",
                "I will face my fear."
            ),
        ]),
        [
            ("Fear is the mind-killer.".to_owned(), None),
            ("I will face my fear.".to_owned(), Some("N2".to_owned()))
        ]
    );
}

#[test]
fn a_note_inside_a_highlight_stays_there_when_a_later_highlight_ends_at_its_location() {
    assert_eq!(
        notes_of(&[
            (
                "Highlight",
                "100-110",
                "Monday, January 4, 2016 9:00:00 AM",
                "Fear is the mind-killer."
            ),
            ("Note", "105", "Monday, January 4, 2016 9:01:00 AM", "N1"),
            (
                "Highlight",
                "105-105",
                "Monday, January 4, 2016 9:10:00 AM",
                "I will face my fear."
            ),
        ]),
        [
            ("Fear is the mind-killer.".to_owned(), Some("N1".to_owned())),
            ("I will face my fear.".to_owned(), None)
        ]
    );
}

#[test]
fn a_note_goes_to_the_highlight_of_its_time_when_an_earlier_highlight_ends_at_its_location() {
    let (first, second) = ("Fear is the mind-killer.", "I will face my fear.");
    assert_eq!(
        notes_of(&[
            (
                "Highlight",
                "100-104",
                "Monday, January 4, 2016 9:00:00 AM",
                first
            ),
            ("Note", "104", "Monday, January 4, 2016 9:01:00 AM", "N1"),
            ("Note", "104", "Monday, January 4, 2016 9:10:00 AM", "N2"),
            (
                "Highlight",
                "104-105",
                "Monday, January 4, 2016 9:10:00 AM",
                second
            ),
        ]),
        [
            (first.to_owned(), Some("N1".to_owned())),
            (second.to_owned(), Some("N2".to_owned()))
        ]
    );
}

#[test]
fn a_note_without_a_time_that_reads_stays_with_the_highlight_before_it() {
    let (first, second) = ("Fear is the mind-killer.", "I will face my fear.");
    assert_eq!(
        notes_of(&[
            ("Highlight", "100-110", "an unknown day", first),
            ("Note", "105", "an unknown day", "N1"),
            ("Highlight", "105-105", "an unknown day", second),
        ]),
        [
            (first.to_owned(), Some("N1".to_owned())),
            (second.to_owned(), None)
        ]
    );
}
