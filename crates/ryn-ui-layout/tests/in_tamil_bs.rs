//! The page of a source of books with long words, at each size of the window.

mod common;

use common::*;
use gpui::TestAppContext;
use gpui::accesskit::Role;
use ryn_api::*;

const LONG: &str = "வாசிப்பாளர்களுக்கான தேர்ந்தெடுக்கப்பட்ட செவ்வியல் புத்தகங்கள்";

/// Larger text at 200 % leaves 640 × 400 of the window of 1280 × 800.
const SIZES: [(LargerText, f32, f32); 3] = [
    (LargerText::Off, 1280., 800.),
    (LargerText::Off, 960., 640.),
    (LargerText::Percent200, 1280., 800.),
];

fn in_tamil() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ta".to_owned(),
        wanted: "ta".to_owned(),
    });
}

/// The controls and the words that are cut at the left or at the right of the window.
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
    in_tamil();
    let mut faults = Vec::new();
    for (larger, width, height) in SIZES {
        let mut cx = TestAppContext::single();
        let fake = long_source();
        let source = fake.source.clone();
        let (view, vcx) = open_source(&mut cx, fake, larger, width, height);
        let mut add = |place: &str, found: Vec<String>| {
            faults.extend(
                found
                    .into_iter()
                    .map(|fault| format!("{larger:?} {width}x{height} {place}: {fault}")),
            );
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
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn the_last_books_end_over_the_bar_of_the_selection() {
    in_tamil();
    for (larger, width, height) in SIZES {
        let mut cx = TestAppContext::single();
        let (_view, vcx) = open_source(&mut cx, long_source(), larger, width, height);
        press(vcx, "end");
        press(vcx, "secondary-a");
        press(vcx, "end");
        let last = source_bounds(vcx, "source-tile b12").unwrap_or_else(|| {
            panic!(
                "{larger:?} {width}x{height}: no last tile, {:?}",
                focused(vcx)
            )
        });
        let bar = bounds(vcx, "selection-bar");
        let top = bounds(vcx, "source-books").top();
        let over = f(last.bottom()) <= f(bar.top()) - 8. + 0.5;
        // A tile that is higher than the room shows its top.
        let higher = f(last.size.height) > f(bar.top()) - f(top) - 8.;
        assert!(
            over || (higher && (f(last.top()) - f(top)).abs() < 1.),
            "{larger:?} {width}x{height}: the last book {last:?} ends 8 px over the bar {bar:?}"
        );
    }
}
