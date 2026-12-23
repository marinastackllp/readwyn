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
            Money (Felix Martin)\n- Your Highlight on Location 700-701 | Added on Monday, January 4, 2016 9:26:00 AM\n\n <You have reached the clipping limit for this item>\n==========\n";
    let clips = parse(file);
    let refs: Vec<&Clipping> = clips.iter().collect();
    let found = annotations("documents/Money_B00F1W0DAO.azw", &refs);
    let texts: Vec<&str> = found.iter().map(|a| a.text.as_str()).collect();
    assert_eq!(
        texts,
        [
            "The problem is that money",
            "social technology",
            "End of the limit"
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
    let books = vec![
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
    let found = by_book(&clips, &books).found;
    let titles = |path: &str| -> Vec<&str> {
        found
            .get(path)
            .map(|c| c.iter().map(|c| c.title.as_str()).collect())
            .unwrap_or_default()
    };
    assert_eq!(titles("documents/Dune.kfx"), ["Dune"]);
    assert_eq!(titles("documents/Dune Messiah.kfx"), ["Dune Messiah"]);
    assert_eq!(
        titles("documents/Red Rising_ABC.azw"),
        ["Red Rising (The Red Rising Trilogy, Book 1)"]
    );
    assert_eq!(titles("documents/A Primer_CD46.azw").len(), 1);
    assert_eq!(found.values().map(Vec::len).sum::<usize>(), 4);
}

#[test]
fn two_full_names_with_a_comma_between_them_stay() {
    assert_eq!(
        author_name("Terry Pratchett, Neil Gaiman"),
        "Terry Pratchett, Neil Gaiman"
    );
}
