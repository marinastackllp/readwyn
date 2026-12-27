use ryn_api::ApiError;
use ryn_api::HighlightColor::{Pink, Yellow};

use super::*;

fn book(id: u64) -> BookTarget {
    BookTarget {
        library: LibraryId("a".into()),
        book: BookId(id),
    }
}

fn pick(colours: &PickedColours, colour: HighlightColor) -> ColourPick {
    colours.begin(&book(1), &NoteEdit::color("tea".into(), colour))
}

fn refuse() -> ApiResult<()> {
    Err(ApiError::other("The other computer is offline."))
}

#[test]
fn the_last_pick_counts_before_and_after_its_store() {
    let colours = PickedColours::default();
    assert_eq!(colours.last(&book(1), "tea"), None);
    let pink = pick(&colours, Pink);
    let yellow = pick(&colours, Yellow);
    assert_eq!(colours.last(&book(1), "tea"), Some(Yellow));
    assert_eq!(colours.last(&book(1), "gulls"), None);
    assert_eq!(colours.last(&book(2), "tea"), None);
    pink.store(|| Ok(())).unwrap();
    assert_eq!(colours.last(&book(1), "tea"), Some(Yellow));
    yellow.store(|| Ok(())).unwrap();
    assert_eq!(colours.last(&book(1), "tea"), Some(Yellow));
}

#[test]
fn a_refused_pick_gives_way_to_the_colour_that_the_library_took() {
    let colours = PickedColours::default();
    pick(&colours, Pink).store(refuse).unwrap_err();
    assert_eq!(colours.last(&book(1), "tea"), None);
    pick(&colours, Pink).store(|| Ok(())).unwrap();
    pick(&colours, Yellow).store(refuse).unwrap_err();
    assert_eq!(colours.last(&book(1), "tea"), Some(Pink));
    assert!(
        is_new_colour(Yellow, colours.last(&book(1), "tea"), Yellow),
        "the user cannot pick the refused colour again while the page shows it"
    );
}

#[test]
fn a_note_is_no_pick_of_a_colour() {
    let colours = PickedColours::default();
    let note = NoteEdit::note("tea".into(), "gulls".into());
    colours.begin(&book(1), &note).store(|| Ok(())).unwrap();
    assert_eq!(colours.last(&book(1), "tea"), None);
}
