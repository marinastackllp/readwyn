use super::*;

fn width_of(text: &str) -> f32 {
    text.chars().count() as f32 * 13.5
}

#[test]
fn a_sense_without_spaces_wraps_inside_the_text_column() {
    let text = "我们的心情容易带来一连串的画面就像打瞌睡时看到的幻灯片一样在某些沉闷孤寂的状态下多萝西娅一生都会看到圣彼得大教堂的广阔巨大";
    let text: String = text.chars().cycle().take(60).collect();
    let limit = TEXT_WIDTH - NUMBER_WIDTH;
    let lines = wrap_ranges(&text, limit, limit, &mut |range, limit| {
        width_of(&text[range]) <= limit
    });
    assert!(lines.len() >= 3, "{lines:?}");
    for range in &lines {
        assert!(width_of(&text[range.clone()]) <= limit, "{range:?}");
    }
    assert_eq!(
        lines
            .iter()
            .map(|r| text[r.clone()].to_owned())
            .collect::<String>(),
        text
    );
    let url = "https://example.com/a/very/long/path/that/has/no/spaces/at/all/in/it";
    for range in wrap_ranges(url, 200.0, 200.0, &mut |range, limit| {
        width_of(&url[range]) <= limit
    }) {
        assert!(width_of(&url[range]) <= 200.0);
    }
    let words = "sad and alone, as if left behind";
    let lines: Vec<&str> = wrap_ranges(words, 200.0, 200.0, &mut |range, limit| {
        width_of(&words[range]) <= limit
    })
    .into_iter()
    .map(|r| &words[r])
    .collect();
    assert_eq!(lines, ["sad and alone,", "as if left", "behind"]);
}

#[test]
fn a_clamped_sense_without_spaces_ends_with_a_mark_inside_its_width() {
    let text: String = "我们的心情容易带来一连串的画面"
        .chars()
        .cycle()
        .take(60)
        .collect();
    let lines = clamp_lines(&text, 200.0, 300.0, 2, &mut width_of);
    assert_eq!(lines.len(), 2);
    assert!(width_of(&lines[0]) <= 200.0);
    assert!(width_of(&lines[1]) <= 300.0);
    assert!(lines[1].ends_with('…'));
    let lines = clamp_lines(
        "sad and alone, as if left behind by everyone",
        200.0,
        200.0,
        1,
        &mut width_of,
    );
    assert_eq!(lines, ["sad and…"]);
    let numbered = format!("1 {text}");
    let lines = clamp_lines(&numbered, 200.0, 200.0, 1, &mut width_of);
    assert!(width_of(&lines[0]) > 150.0, "{lines:?}");
}

fn rect(x: f32, y: f32) -> Rect {
    Rect {
        x,
        y,
        width: 50.0,
        height: 20.0,
    }
}

fn place(term: (Rect, Rect), height: f32) -> Placement {
    placement(term, height, BODY_HEIGHT, 1280.0, 8.0, 792.0)
}

#[test]
fn a_short_body_shrinks_from_its_own_height() {
    let term = (rect(200.0, 266.0), rect(200.0, 266.0));
    let (natural, body) = (300.0, 150.0);
    let place = placement(term, natural, body, 1280.0, 8.0, 544.0);
    let height = natural - body + place.body;
    assert!(place.top + height <= 544.0, "{place:?}");
    assert!(place.top >= 266.0 + 20.0, "{place:?}");
    assert_eq!(place.body, 100.0);
}

#[test]
fn the_popover_opens_under_the_term_or_above_it() {
    let term = (rect(200.0, 100.0), rect(200.0, 100.0));
    assert_eq!(
        place(term, 300.0),
        Placement {
            left: 182.0,
            top: 128.0,
            body: BODY_HEIGHT
        }
    );
    let low = (rect(200.0, 600.0), rect(200.0, 600.0));
    assert_eq!(place(low, 300.0).top, 292.0);
    let two = (rect(200.0, 100.0), rect(0.0, 130.0));
    assert_eq!(place(two, 300.0).top, 158.0);
    let right = (rect(1200.0, 100.0), rect(1200.0, 100.0));
    assert_eq!(place(right, 300.0).left, 1280.0 - WIDTH - 8.0);
}

#[test]
fn without_room_on_either_side_the_body_is_shorter() {
    let term = (rect(200.0, 400.0), rect(200.0, 400.0));
    let place = place(term, 420.0);
    assert_eq!((place.top, place.body), (8.0, BODY_HEIGHT - 36.0));
    assert_eq!(place.top + 420.0 - 36.0, 400.0 - GAP);
}

#[test]
fn the_part_of_speech_is_in_tracked_capitals() {
    let set = POS_STYLE.set("phrasal verb");
    assert_eq!(set.replace(['\u{200A}', '\u{2060}'], ""), "PHRASAL VERB");
    assert!(set.contains('\u{200A}'), "tracked: {set:?}");
    let board = include_str!("../../../../design/quire/NotebookNotLoaded.dc.html");
    let of_the_board = format!(
        ".pos{{font-size:{}px;font-weight:{};letter-spacing:.{:02}em;text-transform:uppercase;",
        POS_STYLE.size,
        POS_STYLE.weight,
        (POS_STYLE.tracking * 100.).round()
    );
    assert!(board.contains(&of_the_board), "{of_the_board}");
}

#[test]
fn a_phrase_shows_the_label_of_all_its_numbered_senses() {
    let sense = |number, text: &str| Sense {
        number: Some(number),
        text: text.into(),
        ..Sense::default()
    };
    let phrase = Phrase {
        term: "blow someone away".into(),
        parts: vec![PartOfSpeech {
            name: "phrasal verbs".into(),
            label: Some("informal".into()),
            senses: vec![
                sense(1, "kill someone using a firearm."),
                sense(2, "impress someone greatly."),
            ],
        }],
        ..Phrase::default()
    };
    let pieces = phrase_pieces(&phrase);
    let line: String = pieces.iter().map(|(_, text)| text.as_str()).collect();
    assert_eq!(
        line,
        "blow someone away informal 1 kill someone using a firearm. 2 impress someone greatly."
    );
    let label = pieces.iter().find(|(_, text)| text.contains("informal"));
    assert_eq!(label.map(|(piece, _)| *piece), Some(Piece::Label));
}
