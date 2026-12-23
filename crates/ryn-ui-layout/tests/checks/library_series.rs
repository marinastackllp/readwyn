//! The sort by author, the genre and tag sections of the Filter menu, group series, and
//! the page of a series (`LibrarySortAuthor.dc.html`, `LibraryFilterGenre.dc.html`,
//! `LibraryGroupSeries.dc.html`, `LibraryGroupSeriesDrawn.dc.html`,
//! `LibraryGroupSeriesList.dc.html`, `LibrarySeries.dc.html`).
//!
//! A screen reader and the arrow keys on the tile of a series and on Group series.

use crate::common;

use common::*;
use gpui::TestAppContext;
use gpui::accesskit::Role;
use ryn_api::*;
use ryn_ui::window::Menu;
use ryn_view::state::{FacetKind, Layout, Screen};

const SERIES: &str = "Chronicles of Barsetshire";

fn series_row(id: u64, books: u64) -> BookRow {
    let rows: Vec<BookRow> = (0..books)
        .map(|i| {
            let mut book = row(id + i, &format!("Book {i}"), &["Anthony Trollope"]);
            book.series = Some(SeriesRef {
                name: SERIES.into(),
                index: i as f64 + 1.,
            });
            book
        })
        .collect();
    let mut head = rows[0].clone();
    head.series_group = Some(Box::new(SeriesGroup {
        name: SERIES.into(),
        rows,
        size: Some(books as u32 + 1),
        read: Some(1),
    }));
    head
}

fn grouped_library(books: u64) -> Fake {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.rows.push(series_row(10, books));
    fake
}

fn page() -> SeriesPage {
    let book = |id, title: &str, number: f64, finished| SeriesPlace::Book {
        number,
        row: row(id, title, &["Anthony Trollope"]),
        finished,
    };
    SeriesPage {
        name: SERIES.into(),
        authors: vec!["Anthony Trollope".into()],
        books: 3,
        size: Some(4),
        read: Some(1),
        next: Some(SeriesNext {
            step: SeriesStep::Start,
            book: BookId(2),
            title: "Barchester Towers".into(),
        }),
        places: vec![
            book(1, "The Warden", 1., true),
            book(2, "Barchester Towers", 2., false),
            SeriesPlace::Missing { from: 3, to: 3 },
            book(4, "Framley Parsonage", 4., false),
        ],
    }
}

#[test]
fn the_sort_by_author_shows_the_author_column_and_leaves_out_added() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![detail(row(1, "Persuasion", &["Jane Austen"]))]);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.set_layout(Layout::List, cx));
    assert!(vcx.debug_bounds("th-author").is_none());
    assert!(vcx.debug_bounds("th-added").is_some());
    update(&view, vcx, |v, _, cx| v.sort_by(SortKey::Author, cx));
    settle(vcx);
    let author = bounds(vcx, "th-author");
    let status = bounds(vcx, "th-status");
    assert!(
        f(author.right()) <= f(status.left()),
        "{author:?} {status:?}"
    );
    let last = bounds(vcx, "th-last");
    assert_eq!(f(last.right()), f(bounds(vcx, "list-head").right()));
    update(&view, vcx, |v, _, _| {
        assert!(
            !v.state.library.query.descending,
            "Author starts with A to Z"
        );
    });
}

#[test]
fn the_filter_panel_has_genre_and_tag_after_shelf_and_before_author() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.facets.genres = vec![value("fantasy", 44), value("literary-fiction", 58)];
    fake.facets.tags = vec![value("Reread", 12)];
    fake.facets.authors = vec![value("George Eliot", 4)];
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    let genres = bounds(vcx, "filter-genres");
    let tags = bounds(vcx, "filter-tags");
    assert!(f(genres.bottom()) <= f(tags.top()), "{genres:?} {tags:?}");
    update(&view, vcx, |v, _, cx| {
        v.toggle_facet(FacetKind::Tag, "Reread", cx);
        v.toggle_facet(FacetKind::Genre, "fantasy", cx);
    });
    settle(vcx);
    assert!(vcx.debug_bounds("filter-chips").is_some());
    update(&view, vcx, |v, _, _| assert_eq!(v.state.filter_count(), 2));
}

/// `LibraryFilter.dc.html`: the Series select is `inp sel sm`, and `.inp` sets
/// `font: inherit` after `.sm`, so it has the text of the panel on a 20 px line, 5 px of
/// padding, and a 1 px edge: 32 px high. The line "3 of 96 authors" over it has 2 px of
/// padding at its top (17 px line).
#[test]
fn the_series_select_of_the_filter_panel_has_the_text_of_the_panel() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.facets.authors = (0..6)
        .map(|i| value(&format!("Author {i}"), 6 - i))
        .collect();
    fake.facets.series = vec![value(SERIES, 6)];
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    let select = bounds(vcx, "filter-series");
    assert_eq!(f(select.size.height), 32., "{select:?}");
    // Lines of 17 px under 2 px of padding (the test text can wrap).
    let more = bounds(vcx, "filter-authors-more");
    assert_eq!((f(more.size.height) - 2.) % 17., 0., "{more:?}");
}

/// `LibraryGroupSeriesList.dc.html`: the stars of the list are glyphs ★ of the body text
/// with `letter-spacing: 1px`, 14 px apart: a cell of 13 px for each, and 1 px between
/// them. The width does not come from the glyph ★ of a fallback font, which has another
/// width on each system.
#[test]
fn the_stars_of_the_list_stand_14_px_apart() {
    let mut cx = TestAppContext::single();
    let mut book = row(1, "Middlemarch", &["George Eliot"]);
    book.rating = Some(16);
    let (view, vcx) = open(
        &mut cx,
        Fake::new(vec![detail(book)]),
        Appearance::default(),
        1280.,
        800.,
    );
    update(&view, vcx, |v, _, cx| v.set_layout(Layout::List, cx));
    settle(vcx);
    let stars = bounds(vcx, "list-stars 1");
    assert_eq!(f(stars.size.width), 5. * 13. + 4., "{stars:?}");
}

#[test]
fn a_library_without_tags_or_genres_has_no_such_section() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    assert!(vcx.debug_bounds("filter-genres").is_none());
    assert!(vcx.debug_bounds("filter-tags").is_none());
}

#[test]
fn the_switch_of_the_sort_menu_turns_the_groups_on_and_the_menu_stays_open() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Sort, cx));
    let menu = bounds(vcx, "sort-menu");
    assert_eq!(f(menu.size.width), 240., "{menu:?}");
    update(&view, vcx, |v, _, cx| v.set_group_series(true, cx));
    settle(vcx);
    update(&view, vcx, |v, _, _| {
        assert!(v.state.appearance.group_series);
        assert!(v.state.list_query().group_series);
        assert_eq!(v.desk.menu, Some(Menu::Sort));
    });
}

#[test]
fn the_tile_of_a_series_lays_three_covers_as_on_the_board() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open(
        &mut cx,
        grouped_library(5),
        Appearance::default(),
        1280.,
        800.,
    );
    let stack = bounds(vcx, "series-stack");
    let tile = bounds(vcx, "series-tile 10");
    let front = bounds(vcx, "stack-cover 10");
    let middle = bounds(vcx, "stack-cover 11");
    let back = bounds(vcx, "stack-cover 12");
    assert!(
        vcx.debug_bounds("stack-cover 13").is_none(),
        "three at most"
    );
    assert_eq!(stack.size.width, tile.size.width);
    let width = f(stack.size.width);
    // `.c1`, `.c2`, `.c3`: the covers step 11 % to the right and up.
    assert_eq!(f(front.left()), f(stack.left()));
    assert!((f(middle.left()) - f(stack.left()) - width * 0.11).abs() < 1.);
    assert!((f(back.left()) - f(stack.left()) - width * 0.22).abs() < 1.);
    assert_eq!(f(back.top()), f(stack.top()));
    assert!(f(front.top()) > f(middle.top()) && f(middle.top()) > f(back.top()));
    assert!(
        (f(front.bottom()) - f(stack.bottom())).abs() <= 2.,
        "{front:?} {stack:?}"
    );
    assert!((f(front.size.width) - width * 0.78).abs() < 1.);
}

#[test]
fn a_series_of_two_books_shows_two_covers() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open(
        &mut cx,
        grouped_library(2),
        Appearance::default(),
        1280.,
        800.,
    );
    let stack = bounds(vcx, "series-stack");
    let back = bounds(vcx, "stack-cover 11");
    assert_eq!(f(back.top()), f(stack.top()));
    assert!(vcx.debug_bounds("stack-cover 12").is_none());
}

#[test]
fn a_series_in_the_table_has_the_stack_in_the_place_of_the_thumbnail() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        grouped_library(3),
        Appearance::default(),
        1280.,
        800.,
    );
    update(&view, vcx, |v, _, cx| v.set_layout(Layout::List, cx));
    settle(vcx);
    let stack = bounds(vcx, "series-stack");
    assert_eq!(f(stack.size.width), 30.);
    assert_eq!(f(stack.size.height), 45.);
}

#[test]
fn the_page_of_a_series_shows_numbers_marks_and_empty_places() {
    let mut cx = TestAppContext::single();
    let mut fake = grouped_library(3);
    fake.series_page = page();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.open_series(SERIES, cx));
    settle(vcx);
    assert!(vcx.debug_bounds("series-finished 1").is_some());
    assert!(vcx.debug_bounds("series-finished 2").is_none());
    let book = bounds(vcx, "series-book 2");
    let gap = bounds(vcx, "series-gap 3");
    let next = bounds(vcx, "series-book 4");
    // The tiles keep a fractional width; the layout rounds each edge to a pixel, so two
    // tiles of one width can differ by 1 px.
    assert!(
        (f(gap.size.width) - f(book.size.width)).abs() <= 1.,
        "{gap:?} {book:?}"
    );
    assert!(f(book.right()) < f(gap.left()) && f(gap.right()) < f(next.left()));
    // `.ser-h`: the line and the button, 12 px under the toolbar.
    let head = bounds(vcx, "series-head");
    let button = bounds(vcx, "series-next");
    assert_eq!(f(button.top()), 52. + 12.);
    assert_eq!(f(button.right()), f(head.right()) - 28.);
    update(&view, vcx, |v, _, _| {
        assert_eq!(v.state.screen, Screen::Series);
    });
}

/// `.tile:hover .cover` (`LibrarySeries.dc.html`): under the pointer, the cover of a book
/// of the page rises 3 px, with a gap in the window colour and a ring in `ctrl-line`
/// around it (`ui::cover_rings`), as a tile of the grid does.
#[test]
fn the_cover_of_a_book_of_the_page_rises_under_the_pointer() {
    let mut cx = TestAppContext::single();
    let mut fake = grouped_library(3);
    fake.series_page = page();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.open_series(SERIES, cx));
    settle(vcx);
    let book = bounds(vcx, "series-book 2");
    let rest = bounds(vcx, "series-book-cover 2");
    assert_eq!(rest.top(), book.top(), "{rest:?} in {book:?}");
    assert!(vcx.debug_bounds("cover-ring").is_none());
    vcx.simulate_mouse_move(book.center(), None, gpui::Modifiers::none());
    settle(vcx);
    let up = bounds(vcx, "series-book-cover 2");
    assert_eq!(f(rest.top() - up.top()), 3., "{up:?} from {rest:?}");
    let ring = bounds(vcx, "cover-ring");
    assert_eq!(f(up.top() - ring.top()), 4., "{ring:?} around {up:?}");
    update(&view, vcx, |v, _, _| {
        assert_eq!(v.desk.hovered_book, Some(BookId(2)))
    });
}

#[test]
fn a_book_of_the_page_goes_back_to_the_page_and_the_page_back_to_the_library() {
    let mut cx = TestAppContext::single();
    let mut fake = grouped_library(3);
    fake.series_page = page();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.open_series(SERIES, cx));
    settle(vcx);
    update(&view, vcx, |v, _, cx| {
        v.state.open_book_from_series(BookId(1));
        v.go(Screen::Book, cx);
    });
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.back_to_library(cx));
    settle(vcx);
    update(&view, vcx, |v, _, cx| {
        assert_eq!(v.state.screen, Screen::Series);
        v.go(Screen::Library, cx);
    });
    settle(vcx);
    assert!(vcx.debug_bounds("series-tile 10").is_some());
}

#[test]
fn the_page_keeps_the_place_of_the_list_of_the_library() {
    let mut cx = TestAppContext::single();
    let mut fake = grouped_library(3);
    fake.series_page = page();
    let mut details = Vec::new();
    for id in 100..200 {
        details.push(detail(row(id, "A book", &["George Eliot"])));
    }
    fake.rows
        .extend(details.iter().map(|d: &BookDetail| d.row.clone()));
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    let scrolled = gpui::ListOffset {
        item_ix: 6,
        offset_in_item: gpui::px(30.),
    };
    update(&view, vcx, |v, _, cx| {
        v.scroll_books_to(scrolled);
        cx.notify();
    });
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.open_series(SERIES, cx));
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.go(Screen::Library, cx));
    settle(vcx);
    update(&view, vcx, |v, _, _| {
        let top = v.books_list_top();
        assert_eq!(top.item_ix, 6);
        assert_eq!(top.offset_in_item, gpui::px(30.));
    });
}

fn click(vcx: &mut gpui::VisualTestContext, name: &'static str, modifiers: gpui::Modifiers) {
    let place = bounds(vcx, name).center();
    vcx.simulate_click(place, modifiers);
    settle(vcx);
}

#[test]
fn a_click_on_the_tile_of_a_series_opens_its_page_and_a_click_on_a_book_opens_the_book() {
    let mut cx = TestAppContext::single();
    let mut fake = grouped_library(3);
    fake.series_page = page();
    fake.details
        .lock()
        .unwrap()
        .push(detail(row(2, "Barchester Towers", &["Anthony Trollope"])));
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    click(vcx, "series-tile 10", gpui::Modifiers::none());
    update(&view, vcx, |v, _, _| {
        assert_eq!(v.state.screen, Screen::Series);
        assert_eq!(v.state.series.name.as_deref(), Some(SERIES));
    });
    click(vcx, "series-book 2", gpui::Modifiers::none());
    update(&view, vcx, |v, _, _| {
        assert_eq!(v.state.screen, Screen::Book);
        assert_eq!(v.state.book.selected, Some(BookId(2)));
        assert_eq!(v.state.back_target(), Screen::Series);
    });
}

#[test]
fn cmd_click_on_a_series_selects_its_books_and_again_takes_them_out() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        grouped_library(3),
        Appearance::default(),
        1280.,
        800.,
    );
    // Cmd on macOS, Ctrl on Linux and Windows.
    let command = gpui::Modifiers::secondary_key();
    click(vcx, "series-tile 10", command);
    update(&view, vcx, |v, _, _| {
        assert_eq!(v.state.screen, Screen::Library);
        assert_eq!(v.state.selection.len(), 3);
    });
    click(vcx, "series-tile 10", command);
    update(&view, vcx, |v, _, _| {
        assert_eq!(v.state.selection.len(), 0);
    });
}

/// Shift+click selects from the start of the selection to the tile of the series, and every
/// book of the series, also if the row stands for a book in the middle of the series.
#[test]
fn shift_click_on_a_series_selects_all_its_books() {
    let shift = gpui::Modifiers::shift();
    let command = gpui::Modifiers::secondary_key();
    for (start, selected) in [
        (vec![], &[10, 11, 12][..]),
        (vec!["tile 1"], &[1, 10, 11, 12]),
        (vec!["tile 20"], &[10, 11, 12, 20]),
    ] {
        let mut cx = TestAppContext::single();
        let mut fake = grouped_library(3);
        let middle = fake.rows[1].series_group.as_ref().unwrap().rows[1].id;
        fake.rows[1].id = middle;
        fake.rows.push(row(20, "Persuasion", &["Jane Austen"]));
        let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
        for tile in &start {
            click(vcx, tile, command);
        }
        click(vcx, "series-tile 11", shift);
        update(&view, vcx, |v, _, _| {
            let books = v.state.selected_books();
            let want: Vec<BookId> = selected.iter().map(|&id| BookId(id)).collect();
            assert_eq!(books, want, "from {start:?}");
            assert!(v.state.row_selected(&v.state.library.rows[1]));
        });
    }
}

/// A second Cmd+click takes the series out, and the next Shift+click starts at the whole
/// series.
#[test]
fn shift_click_from_a_series_selects_all_its_books() {
    let mut cx = TestAppContext::single();
    let mut fake = grouped_library(3);
    fake.rows.push(row(20, "Persuasion", &["Jane Austen"]));
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    let command = gpui::Modifiers::secondary_key();
    click(vcx, "series-tile 10", command);
    click(vcx, "series-tile 10", command);
    click(vcx, "tile 20", gpui::Modifiers::shift());
    update(&view, vcx, |v, _, _| {
        assert_eq!(v.state.selected_books(), [10, 11, 12, 20].map(BookId));
    });
}

/// The tile of a series keeps its whole-pixel width in a `1fr` column of the grid, and
/// the next tile stays at the start of its column.
#[test]
fn the_tile_of_a_series_keeps_its_width_in_the_column_of_the_grid() {
    let mut cx = TestAppContext::single();
    let mut fake = grouped_library(5);
    fake.rows.reverse();
    let (_view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    let series = bounds(vcx, "series-tile 10");
    let next = bounds(vcx, "tile 1");
    assert_eq!(f(series.size.width), 144., "{series:?}");
    let column = 868. / 6. + 24.;
    assert!(
        (f(next.left()) - f(series.left()) - column).abs() <= 1.,
        "{next:?} after {series:?}"
    );
}

/// A series tile has no strip, but it keeps the slot of the
/// strip, so that its name aligns with the titles of its row (`LibraryGroupSeries.dc.html`).
#[test]
fn the_name_of_a_series_aligns_with_the_titles_of_its_row() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open(
        &mut cx,
        grouped_library(5),
        Appearance::default(),
        1280.,
        800.,
    );
    let slot = bounds(vcx, "series-strip 10");
    assert_eq!(f(slot.size.height), 12., "{slot:?}");
    assert!(vcx.debug_bounds("tile-strip-fill 10").is_none());
    let book = bounds(vcx, "tile-title 1");
    let series = bounds(vcx, "series-title 10");
    // Within 1 px: the width of a column has a half pixel, and a cover takes its height
    // from its width.
    assert!(
        (f(series.top()) - f(book.top())).abs() <= 1.,
        "{series:?} beside {book:?}"
    );
}

/// Without "Show progress under covers", no tile keeps the slot, and the titles still
/// align.
#[test]
fn without_the_strips_the_name_of_a_series_still_aligns() {
    let mut cx = TestAppContext::single();
    let appearance = Appearance {
        progress_under_covers: false,
        ..Appearance::default()
    };
    let (_view, vcx) = open(&mut cx, grouped_library(5), appearance, 1280., 800.);
    assert!(vcx.debug_bounds("series-strip 10").is_none());
    let book = bounds(vcx, "tile-title 1");
    let series = bounds(vcx, "series-title 10");
    // Within 1 px: the width of a column has a half pixel, and a cover takes its height
    // from its width.
    assert!(
        (f(series.top()) - f(book.top())).abs() <= 1.,
        "{series:?} beside {book:?}"
    );
}

/// The grid of the page of a series has the `1fr` columns of `LibrarySeries.dc.html`: the
/// tiles keep their fractional width, so the last column ends at the right edge of the
/// head, under the right edge of "Continue". In the Linux captures of 2026-12-02 the
/// tiles were cut to a whole pixel (144 px, board 145 px), and the grid ended 4 px short.
#[test]
fn the_grid_of_a_series_page_ends_at_the_right_edge_of_the_head() {
    let mut cx = TestAppContext::single();
    let mut fake = grouped_library(3);
    fake.series_page = page();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.open_series(SERIES, cx));
    settle(vcx);
    let first = bounds(vcx, "series-book 1");
    let second = bounds(vcx, "series-book 2");
    let button = bounds(vcx, "series-next");
    let pitch = f(second.left()) - f(first.left());
    assert_eq!(pitch - f(first.size.width), 24., "{first:?} {second:?}");
    // The columns from the left edge of the first tile to the right edge of the head.
    let columns = (f(button.right()) - f(first.left()) + 24.) / pitch;
    assert!(
        (columns - columns.round()).abs() < 0.01,
        "{columns} columns: {first:?} {second:?} {button:?}"
    );
}

/// `LibrarySeries.dc.html`, `LibrarySeriesStart.dc.html`, `LibrarySeriesDone.dc.html`:
/// the page of a series ends its top bar with the "Add books" of the library, with its
/// arrow (`.split`). In the eighth capture check the page had one "Add books" button
/// without the arrow.
#[test]
fn the_page_of_a_series_has_the_arrow_of_add_books() {
    let mut cx = TestAppContext::single();
    let mut fake = grouped_library(3);
    fake.series_page = page();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.open_series(SERIES, cx));
    settle(vcx);
    let head = bounds(vcx, "series-header");
    let add = bounds(vcx, "add-books");
    let arrow = bounds(vcx, "add-books-more");
    assert_eq!(f(arrow.left() - add.right()), 1., "{add:?} {arrow:?}");
    assert!(arrow.right() <= head.right(), "{arrow:?} in {head:?}");
    // `debug_bounds` keeps the arrow of the library:
    // the click on the arrow of the page opens the menu.
    vcx.simulate_click(arrow.center(), gpui::Modifiers::none());
    settle(vcx);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.screen, Screen::Series);
        assert_eq!(v.desk.menu, Some(Menu::AddBooks));
    });
    let menu = bounds(vcx, "add-books-menu");
    assert_eq!(f(menu.right()), f(arrow.right()), "{menu:?}");
}

/// Middlemarch, then the tile of a series of 3 books (of 4), 1 of them read.
fn grouped() -> Fake {
    let mut books = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let rows: Vec<BookRow> = (0..3)
        .map(|i| {
            let mut book = row(10 + i, &format!("Book {i}"), &["Anthony Trollope"]);
            book.series = Some(SeriesRef {
                name: SERIES.into(),
                index: i as f64 + 1.,
            });
            book
        })
        .collect();
    let mut head = rows[0].clone();
    head.series_group = Some(Box::new(SeriesGroup {
        name: SERIES.into(),
        rows,
        size: Some(4),
        read: Some(1),
    }));
    books.rows.push(head);
    books.facets.total = 4;
    books
}

/// With Group series, Right moves the cursor onto the tile of a series. The tile takes the
/// focus of the books, the arrow keys move on from it, and Left goes back.
#[test]
fn the_arrow_keys_move_onto_the_tile_of_a_series_and_on_from_it() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with(&mut cx, grouped());
    assert!(
        key_to(vcx, "tab", "Middlemarch", 60),
        "Tab reaches the books"
    );
    press(vcx, "right");
    let series = focused(vcx);
    assert!(
        series
            .as_ref()
            .is_some_and(|(r, n)| *r == Role::Button && n.starts_with(SERIES)),
        "{series:?}"
    );
    press(vcx, "left");
    let book = focused(vcx);
    assert!(
        book.as_ref()
            .is_some_and(|(r, n)| *r == Role::Button && n.starts_with("Middlemarch, by ")),
        "{book:?}"
    );
}

/// The tile of a series has a node of its own: a button that names the series, says that it
/// is a series and what it counts, its place, and what Return does. Otherwise Orca makes
/// its name from its drawn texts. The place counts the tile once, and does not call it a
/// book.
#[test]
fn the_tile_of_a_series_says_that_it_is_a_series_and_its_place() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with(&mut cx, grouped());
    let nodes = tree(vcx);
    let tile = node_of(&nodes, Role::Button, SERIES);
    let words = tile.description().unwrap_or_default();
    assert_eq!(
        words,
        "3 of its 4 books here, 1 read, position 2 of 2, Return opens the page of the series"
    );
}

/// The name of the tile says that it is a series, not the name of a book with the status of
/// one of its books, and Return says the page of the series.
#[test]
fn the_tile_of_a_series_is_named_as_a_series() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with(&mut cx, grouped());
    let nodes = tree(vcx);
    let tile = node_of(&nodes, Role::Button, SERIES);
    let label = tile.label().unwrap_or_default();
    assert_eq!(label, format!("{SERIES} series, by Anthony Trollope"));
    let words = tile.description().unwrap_or_default();
    assert_eq!(
        words,
        "3 of its 4 books here, 1 read, position 2 of 2, Return opens the page of the series"
    );
}

/// The item Group series names itself with a pause between its two lines. Otherwise Orca
/// joins them with no pause, "Group series One tile for each series".
#[test]
fn group_series_says_its_two_lines_with_a_pause() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two());
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Sort, cx));
    let nodes = tree(vcx);
    let item = node_of(&nodes, Role::MenuItemCheckBox, "Group series");
    assert_eq!(item.label(), Some("Group series, One tile for each series"));
}
