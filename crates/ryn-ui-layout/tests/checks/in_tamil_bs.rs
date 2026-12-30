use crate::common::*;
use gpui::TestAppContext;
use gpui::accesskit::Role;
use ryn_api::*;

const LONG: &str = "வாசிப்பாளர்களுக்கான தேர்ந்தெடுக்கப்பட்ட செவ்வியல் புத்தகங்கள்";

type Size = (LargerText, f32, f32);
const USUAL: Size = (LargerText::Off, 1280., 800.);
const SMALL: Size = (LargerText::Off, 960., 640.);
const LARGER: Size = (LargerText::Percent200, 1280., 800.);

fn outside(vcx: &mut gpui::VisualTestContext) -> Vec<String> {
    let nodes = tree(vcx);
    let window = nodes.values().find(|n| n.role() == Role::Window);
    let window = window.and_then(|n| n.bounds()).expect("the window");
    let shown = nodes.values().filter(|n| {
        matches!(
            n.role(),
            Role::Button | Role::Label | Role::MenuItem | Role::MenuItemRadio
        )
    });
    let mut out = Vec::new();
    for node in shown {
        let Some(at) = node.bounds() else { continue };
        if at.x1 <= at.x0 {
            continue;
        }
        if at.x0 < window.x0 - 0.5 || at.x1 > window.x1 + 0.5 {
            out.push(format!("{:?} at {at:?}", node.label().or(node.value())));
        }
    }
    out
}

fn long_source() -> Fake {
    let mut entries = source_entries();
    entries[5].title = LONG.to_owned();
    entries[5].authors = vec![LONG.to_owned(), LONG.to_owned()];
    entries[5].genres = vec![LONG.to_owned(), "Adventure".to_owned()];
    let mut fake = two_books();
    fake.libraries[0].name = LONG.to_owned();
    let fake = with_source(fake, entries);
    fake.source.change(|a| a.sources[0].name = LONG.to_owned());
    fake
}

fn long_queue(state: BookQueueState) -> BookQueue {
    let mut queue = book_queue(state);
    queue.libraries[0].name = LONG.to_owned();
    queue.libraries[0].computer = Some(LONG.to_owned());
    queue.books[0].title = LONG.to_owned();
    queue
}

#[test]
fn no_part_of_the_page_leaves_the_window_with_long_words() {
    ryn_test_rules::own_process!();
    each_part_with_long_words_is_in_the_window(USUAL);
}

#[test]
fn no_part_of_the_page_leaves_a_small_window_with_long_words() {
    ryn_test_rules::own_process!();
    each_part_with_long_words_is_in_the_window(SMALL);
}

#[test]
fn no_part_of_the_page_leaves_the_window_with_long_words_in_larger_text() {
    ryn_test_rules::own_process!();
    each_part_with_long_words_is_in_the_window(LARGER);
}

fn each_part_with_long_words_is_in_the_window((larger, width, height): Size) {
    in_language("ta");
    let mut faults = Vec::new();
    let mut cx = TestAppContext::single();
    let fake = long_source();
    let source = fake.source.clone();
    let (view, vcx) = open_source(&mut cx, fake, larger, width, height);
    let mut add = |place: &str, found: Vec<String>| {
        faults.extend(found.into_iter().map(|fault| format!("{place}: {fault}")));
    };
    add("page", outside(vcx));
    press(vcx, "secondary-a");
    add("selection", outside(vcx));
    press(vcx, "escape");
    update(&view, vcx, |v, w, cx| v.ask_download_shown(w, cx));
    add("question", outside(vcx));
    press(vcx, "escape");
    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(ryn_ui::window::Menu::SourceGenre, cx)
    });
    add("genres", outside(vcx));
    press(vcx, "escape");
    let long = "W".repeat(200);
    update(&view, vcx, |v, _, cx| {
        v.choose_source_genre(Some(long.clone()), cx)
    });
    add("genre", outside(vcx));
    update(&view, vcx, |v, _, cx| v.choose_source_genre(None, cx));
    for state in [
        BookQueueState::Running,
        BookQueueState::Stopped(BookQueueStop::NotAllowed),
    ] {
        source.set_queue(long_queue(state));
        look_at_queue(vcx);
        add("notice", outside(vcx));
    }
    update(&view, vcx, |v, _, cx| v.open_source_entry("b6", cx));
    update(&view, vcx, |v, _, cx| {
        v.desk.sidebar_open = true;
        cx.notify();
    });
    add("book", outside(vcx));
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn the_last_books_end_over_the_bar_of_the_selection() {
    ryn_test_rules::own_process!();
    the_last_book_ends_over_the_bar(USUAL);
}

#[test]
fn the_last_books_end_over_the_bar_of_the_selection_in_a_small_window() {
    ryn_test_rules::own_process!();
    the_last_book_ends_over_the_bar(SMALL);
}

#[test]
fn the_last_books_end_over_the_bar_of_the_selection_in_larger_text() {
    ryn_test_rules::own_process!();
    the_last_book_ends_over_the_bar(LARGER);
}

fn the_last_book_ends_over_the_bar((larger, width, height): Size) {
    in_language("ta");
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_source(&mut cx, long_source(), larger, width, height);
    press(vcx, "end");
    press(vcx, "secondary-a");
    press(vcx, "end");
    let last = source_bounds(vcx, "source-tile b12")
        .unwrap_or_else(|| panic!("no last tile, {:?}", focused(vcx)));
    let bar = bounds(vcx, "selection-bar");
    let top = bounds(vcx, "source-books").top();
    let over = f(last.bottom()) <= f(bar.top()) - 8. + 0.5;
    // 12 px: `TILE_ROOM` of the page.
    let higher = f(last.size.height) + 12. > f(bar.top()) - f(top) - 8.;
    assert!(
        over || (higher && (f(last.top()) - f(top) - 12.).abs() < 1.),
        "the last book {last:?} ends 8 px over the bar {bar:?}"
    );
}

#[test]
fn the_words_of_a_selection_stay_in_their_bar() {
    ryn_test_rules::own_process!();
    the_words_of_the_selection_stay_in_the_bar("Home library", USUAL);
    the_words_of_the_selection_stay_in_the_bar(LONG, USUAL);
}

#[test]
fn the_words_of_a_selection_stay_in_their_bar_in_a_small_window() {
    ryn_test_rules::own_process!();
    the_words_of_the_selection_stay_in_the_bar(LONG, SMALL);
}

#[test]
fn the_words_of_a_selection_stay_in_their_bar_in_larger_text() {
    ryn_test_rules::own_process!();
    the_words_of_the_selection_stay_in_the_bar(LONG, LARGER);
}

fn the_words_of_the_selection_stay_in_the_bar(library: &str, (larger, width, height): Size) {
    in_language("ta");
    let mut cx = TestAppContext::single();
    let mut fake = two_books();
    fake.libraries[0].name = library.to_owned();
    let fake = with_source(fake, source_entries());
    let all = (1..=12).map(|n| (source_file(n, 0).sha256, BookId(1)));
    fake.source.change(|a| a.files = Some(all.collect()));
    let (_view, vcx) = open_source(&mut cx, fake, larger, width, height);
    press(vcx, "secondary-a");
    let words = bounds(vcx, "selection-count");
    let bar = bounds(vcx, "selection-bar");
    assert!(
        f(words.right()) <= f(bar.right()) + 0.5,
        "{library}: {words:?} in {bar:?}"
    );
    assert_eq!(outside(vcx), Vec::<String>::new());
}

#[test]
fn the_buttons_of_the_sidebar_stay_inside_their_card() {
    ryn_test_rules::own_process!();
    in_language("ta");
    let mut cx = TestAppContext::single();
    let mut fake = with_source(two_books(), source_entries());
    fake.libraries[0].name = "Home library".to_owned();
    let source = fake.source.clone();
    let (_view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    let mut queue = book_queue(BookQueueState::Stopped(BookQueueStop::DiskFull));
    // The window shows another library, so the card has "Cancel download".
    queue.libraries[0].id = LibraryId("other".into());
    for book in &mut queue.books {
        book.library = LibraryId("other".into());
    }
    source.set_queue(queue);
    look_at_queue(vcx);
    let card = bounds(vcx, "queue-section");
    let first = bounds(vcx, "queue-button 0");
    let cancel = bounds(vcx, "queue-button 1");
    let padding = f(first.left()) - f(card.left());
    assert!(padding > 0.);
    for button in [first, cancel] {
        assert!(
            f(button.right()) <= f(card.right()) - padding + 0.5,
            "{button:?} in {card:?}"
        );
    }
}

#[test]
fn a_tile_shows_all_the_words_of_a_failed_book() {
    ryn_test_rules::own_process!();
    in_language("ta");
    let mut cx = TestAppContext::single();
    let fake = with_source(two_books(), source_entries());
    fake.source.set_queue(failed_queue());
    let (_view, vcx) = open_source(&mut cx, fake, LargerText::Off, 1280., 800.);
    look_at_queue(vcx);
    let words = bounds(vcx, "source-failed b2");
    assert_eq!(
        f(words.size.height),
        32.,
        "the words need two lines: {words:?}"
    );
    let whole = width_of(ryn_text::text!("book-sources-not-downloaded"), 12.);
    assert!(whole <= 2. * f(words.size.width), "{whole} px in {words:?}");
}
