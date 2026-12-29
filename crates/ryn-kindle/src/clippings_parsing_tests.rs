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
