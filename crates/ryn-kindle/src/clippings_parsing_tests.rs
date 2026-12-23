use super::*;

fn clip(kind: ClipKind, location: (u32, u32), text: &str) -> Clipping {
    Clipping {
        title: "Dune".into(),
        author: None,
        kind,
        page: None,
        location: Some(location),
        added: None,
        text: text.into(),
    }
}

fn local_millis(hour: i8, minute: i8) -> Timestamp {
    let local = jiff::civil::date(2016, 1, 4)
        .at(hour, minute, 0, 0)
        .to_zoned(jiff::tz::TimeZone::system())
        .unwrap();
    Timestamp(local.timestamp().as_millisecond())
}

#[test]
fn mut_a_line_of_facts_without_a_time_keeps_its_location() {
    let clips = parse(
        "Dune (Frank Herbert)\n- Your Highlight on Location 10-12\n\nFear is the mind-killer.\n",
    );
    assert_eq!(clips.len(), 1);
    assert_eq!(clips[0].location, Some((10, 12)));
    assert_eq!(clips[0].kind, ClipKind::Highlight);
    assert_eq!(clips[0].added, None);
}

#[test]
fn mut_the_first_of_several_places_is_the_page_in_any_language() {
    let clips = parse(
        "Geld (Autor)\n- Ihre Markierung auf Seite 5 | bei Position 10-12 | Hinzugefügt am Montag, 4. Januar 2016 09:19:21\n\nText\n==========\n",
    );
    assert_eq!(clips.len(), 1);
    assert_eq!(clips[0].page, Some(5));
    assert_eq!(clips[0].location, Some((10, 12)));
    assert_eq!(clips[0].kind, ClipKind::Highlight);
}

#[test]
fn mut_a_clipping_without_text_in_another_language_is_a_bookmark() {
    let clips = parse(
        "Geld (Autor)\n- Ihr Lesezeichen bei Position 12 | Hinzugefügt am Montag, 4. Januar 2016 09:19:21\n\n\n==========\n",
    );
    assert_eq!(clips.len(), 1);
    assert_eq!(clips[0].text, "");
    assert_eq!(clips[0].kind, ClipKind::Bookmark);
}

#[test]
fn mut_the_day_is_a_short_number_not_the_year() {
    let expected = jiff::civil::date(2023, 11, 3)
        .at(10, 0, 0, 0)
        .to_zoned(jiff::tz::TimeZone::system())
        .unwrap();
    assert_eq!(
        added("Added on Friday, 2023 November 3 10:00:00 AM"),
        Some(Timestamp(expected.timestamp().as_millisecond()))
    );
}

#[test]
fn mut_an_hour_after_noon_adds_twelve_hours() {
    assert_eq!(
        added("Added on Monday, January 4, 2016 1:30:00 PM"),
        Some(local_millis(13, 30))
    );
}

#[test]
fn mut_twelve_in_the_morning_is_midnight() {
    assert_eq!(
        added("Added on Monday, January 4, 2016 12:15:00 AM"),
        Some(local_millis(0, 15))
    );
}

#[test]
fn mut_two_books_with_the_same_name_get_no_clipping() {
    let clips = [clip(ClipKind::Highlight, (1, 1), "x")];
    let books = vec![
        NamedBook {
            path: "documents/Dune.kfx".to_owned(),
            names: vec!["Dune".to_owned()],
            authors: Vec::new(),
        },
        NamedBook {
            path: "documents/Dune 2.kfx".to_owned(),
            names: vec!["Dune".to_owned()],
            authors: Vec::new(),
        },
    ];
    let found = by_book(&clips, &books).found;
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn mut_a_longer_name_before_a_shorter_one_still_wins() {
    let mut messiah = clip(ClipKind::Highlight, (1, 1), "x");
    messiah.title = "Dune Messiah".into();
    let clips = [messiah];
    let books = vec![
        NamedBook {
            path: "documents/Dune Messiah.kfx".to_owned(),
            names: vec!["Dune Messiah".to_owned()],
            authors: Vec::new(),
        },
        NamedBook {
            path: "documents/Dune.kfx".to_owned(),
            names: vec!["Dune".to_owned()],
            authors: Vec::new(),
        },
    ];
    let found = by_book(&clips, &books).found;
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found["documents/Dune Messiah.kfx"].len(), 1);
}

#[test]
fn mut_an_author_with_more_than_one_comma_or_a_semicolon_stays() {
    assert_eq!(author_name("Smith, John, Jr."), "Smith, John, Jr.");
    assert_eq!(
        author_name("Martin, Felix; Anne Smith"),
        "Martin, Felix; Anne Smith"
    );
    assert_eq!(
        author_name("Martin, Felix; Smith, John"),
        "Martin, Felix; Smith, John"
    );
}

#[test]
fn mut_highlights_that_do_not_overlap_both_stay_when_one_text_holds_the_other() {
    let short = clip(ClipKind::Highlight, (10, 11), "Fear is the mind-killer.");
    let long = clip(
        ClipKind::Highlight,
        (50, 52),
        "I must not fear. Fear is the mind-killer.",
    );
    let found = annotations("documents/Dune.kfx", &[&short, &long]);
    let texts: Vec<&str> = found.iter().map(|a| a.text.as_str()).collect();
    assert_eq!(
        texts,
        [
            "Fear is the mind-killer.",
            "I must not fear. Fear is the mind-killer."
        ]
    );
}

#[test]
fn mut_a_note_inside_a_range_joins_it_and_a_note_after_every_range_joins_none() {
    let first = clip(ClipKind::Highlight, (10, 12), "Fear is the mind-killer.");
    let second = clip(ClipKind::Highlight, (600, 601), "The end of all.");
    let inside = clip(ClipKind::Note, (11, 11), "inside");
    let after = clip(ClipKind::Note, (900, 900), "far");
    let found = annotations("documents/Dune.kfx", &[&first, &second, &inside, &after]);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].text, "Fear is the mind-killer.");
    assert_eq!(found[0].note.as_deref(), Some("inside"));
    assert_eq!(found[1].text, "The end of all.");
    assert_eq!(found[1].note, None);
}
