//! The sample highlights and notes of the capture screens: the Notebook and the reader.

use super::*;

/// The highlights and the notes of a book in the book list of the Notebook preview.
pub(crate) fn notebook_counts(title: &str) -> (u32, u32) {
    match title {
        "Middlemarch" => (14, 3),
        "Piranesi" => (31, 0),
        "Jane Eyre" => (41, 6),
        "Persuasion" => (22, 0),
        "Station Eleven" => (17, 2),
        "Klara and the Sun" => (9, 0),
        _ => (0, 0),
    }
}

pub(crate) fn wadded_context() -> AnnotationContext {
    AnnotationContext {
        before: "Some discouragement, some faintness of heart at the new real future which replaces the imaginary, is not unusual, and we do not expect people to be deeply moved by what is not unusual.\nThat element of tragedy which lies in the very fact of frequency, has not yet wrought itself into the coarse emotion of mankind. ".into(),
        after: "¹\nHowever, Dorothea was crying, and if she had been required to state the cause, she could only have done so in some such general words as I have already used.".into(),
        notes: vec![Footnote {
            label: "1".into(),
            text: "“wadded”: padded, as clothes are with cotton wool. Note from this edition."
                .into(),
            place: Some(LabelPlace::After(0)),
        }],
    }
}

/// The highlights of Middlemarch after the part of the list that a notebook board shows:
/// chapter, page of 880, text. The boards count 14 highlights and 3 notes for the book.
/// The boards end the list of "Book II · Chapter XX" with the pink highlight of ~p. 196,
/// so the rest starts in the next chapter, and its pages only go up.
pub(crate) const MIDDLEMARCH_REST: [(&str, u32, &str); 12] = [
    (
        "Book II · Chapter XXI",
        197,
        "Mr. Casaubon, as might be expected, spent a great deal of his time in the Vatican library.",
    ),
    (
        "Book II · Chapter XXI",
        198,
        "Dorothea had been accustomed to think of her husband’s learning as a wide landscape.",
    ),
    (
        "Book II · Chapter XXI",
        205,
        "We are all of us born in moral stupidity, taking the world as an udder to feed our supreme selves.",
    ),
    (
        "Book III · Chapter XXVII",
        262,
        "Your pier-glass or extensive surface of polished steel made to be rubbed by a housemaid, will be minutely and multitudinously scratched in all directions.",
    ),
    (
        "Book VIII · Chapter LXXII",
        760,
        "What do we live for, if it is not to make life less difficult to each other?",
    ),
    (
        "Book VIII · Chapter LXXVI",
        790,
        "The presence of a noble nature, generous in its wishes, ardent in its charity, changes the lights for us.",
    ),
    (
        "Finale",
        872,
        "Every limit is a beginning as well as an ending.",
    ),
    (
        "Finale",
        873,
        "Who can quit young lives after being long in company with them, and not desire to know what befell them in their after-years?",
    ),
    (
        "Finale",
        878,
        "There is no creature whose inward being is so strong that it is not greatly determined by what lies outside it.",
    ),
    (
        "Finale",
        879,
        "Her full nature, like that river of which Cyrus broke the strength, spent itself in channels which had no great name on the earth.",
    ),
    (
        "Finale",
        880,
        "For the growing good of the world is partly dependent on unhistoric acts.",
    ),
    (
        "Finale",
        880,
        "Half owing to the number who lived faithfully a hidden life, and rest in unvisited tombs.",
    ),
];

/// The highlights of Middlemarch that the notebook boards count but do not show: with
/// `have`, 14 highlights (6 yellow, 3 pink, 4 blue, 1 green) and 3 notes, as
/// `Notebook.dc.html`, `NotebookContext.dc.html`, `NotebookEdit.dc.html`, and
/// `BookHighlights.dc.html` give, and as the list of the books says (`notebook_counts`).
/// They come after the highlights that `have` shows. With `unplaced`, they are highlights
/// that this copy does not have, so that they come after the ones of `NotebookEdit`.
pub(crate) fn middlemarch_rest(have: &[Annotation], unplaced_too: bool) -> Vec<Annotation> {
    let colours = [
        (HighlightColor::Yellow, 6_usize),
        (HighlightColor::Pink, 3),
        (HighlightColor::Blue, 4),
        (HighlightColor::Green, 1),
    ]
    .into_iter()
    .flat_map(|(colour, total)| {
        let shown = have.iter().filter(|a| a.color == colour).count();
        std::iter::repeat_n(colour, total.saturating_sub(shown))
    });
    let notes = 3usize.saturating_sub(have.iter().filter(|a| a.note.is_some()).count());
    MIDDLEMARCH_REST
        .iter()
        .zip(colours)
        .enumerate()
        .map(|(i, ((chapter, page, text), colour))| {
            let id = format!("rest-{i}");
            let note = (i < notes).then_some("Read this one aloud at book club.");
            let rest = annotation(
                &id,
                text,
                colour,
                note,
                chapter,
                PageNumber::Estimated {
                    page: *page,
                    of: 880,
                },
            );
            if unplaced_too {
                Annotation {
                    note: rest.note.clone(),
                    kind: rest.kind,
                    ..unplaced(&id, text, colour)
                }
            } else {
                rest
            }
        })
        .collect()
}

/// A highlight that this copy of the book does not have: no page, no context.
pub(crate) fn unplaced(id: &str, text: &str, color: HighlightColor) -> Annotation {
    Annotation {
        page: None,
        context: None,
        chapter_title: None,
        ..annotation(id, text, color, None, "", PageNumber::Percent(0))
    }
}

pub(crate) fn annotation(
    id: &str,
    text: &str,
    color: HighlightColor,
    note: Option<&str>,
    chapter: &str,
    page: PageNumber,
) -> Annotation {
    Annotation {
        id: id.into(),
        source: "kobo".into(),
        kind: if note.is_some() {
            AnnotationKind::Note
        } else {
            AnnotationKind::Highlight
        },
        color,
        text: text.into(),
        note: note.map(str::to_owned),
        chapter_title: Some(chapter.into()),
        chapter_index: Some(0),
        chapter_progress: 0.0,
        created: None,
        modified: None,
        context: Some(AnnotationContext {
            before: "Some discouragement, some faintness of heart. ".into(),
            after: " However, Dorothea was crying.".into(),
            notes: vec![],
        }),
        anchor: None,
        location: None,
        page: Some(page),
    }
}
