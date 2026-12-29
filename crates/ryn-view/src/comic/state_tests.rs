use std::path::PathBuf;

use ryn_api::{ApiError, ComicPage, SeriesRef};

use super::*;

fn library() -> LibraryId {
    LibraryId("home".into())
}

fn comic(pages: usize) -> ComicBook {
    ComicBook {
        book: BookId(7),
        title: "The Lantern Keeper".into(),
        pages: (0..pages)
            .map(|i| ComicPage {
                name: format!("p{i}.jpg"),
                width: 600,
                height: 900,
                spread: false,
            })
            .collect(),
        direction: ReadingDirection::LeftToRight,
        position: None,
        series: None,
        bookmarks: Vec::new(),
    }
}

fn state(pages: usize) -> ComicState {
    ComicState::new(
        Source::Library(library()),
        comic(pages),
        ReaderSettings::default(),
    )
}

fn place(page: usize) -> ReadingPosition {
    ReadingPosition {
        chapter: format!("p{page}.jpg"),
        offset: page as u32,
    }
}

#[test]
fn the_reader_opens_at_the_stored_place() {
    let mut book = comic(10);
    book.position = Some(place(3));
    let state = ComicState::new(Source::Library(library()), book, ReaderSettings::default());
    assert_eq!(state.page, 3);
    assert_eq!(state.saved, Some(place(3)));
    assert_eq!(state.unsaved_position(), None);
}

#[test]
fn a_turn_stops_at_the_first_and_the_last_page() {
    let mut state = state(3);
    assert_eq!(state.turn_target(-1), None);
    assert_eq!(state.turn_target(1), Some(1));
    state.page = 2;
    assert_eq!(state.turn_target(1), None);
    assert_eq!(state.turn_target(-1), Some(1));
}

#[test]
fn a_drag_along_the_track_goes_to_the_spread_at_its_place() {
    let mut state = state(10);
    state.area = (1280.0, 800.0);
    let targets = [0.0, 0.15, 0.35, 1.0].map(|x| state.scrub_target(x));
    assert_eq!(targets, [0, 2, 4, 9]);
    state.comic.direction = ReadingDirection::RightToLeft;
    let targets = [1.0, 0.85, 0.65, 0.0].map(|x| state.scrub_target(x));
    assert_eq!(targets, [0, 2, 4, 9]);
}

#[test]
fn a_spread_that_shows_is_read_to_its_last_page() {
    let mut state = state(5);
    state.page = 3;
    let spread = Spread { first: 3, last: 4 };
    assert_eq!(state.lay_out((1280.0, 800.0)), Some(spread));
    assert_eq!(state.percent(), 100.0);
    assert_eq!(state.unsaved_position(), Some(place(4)));
}

#[test]
fn a_go_to_stays_in_the_comic_and_clears_the_scroll() {
    let mut state = state(3);
    state.scroll = (10.0, 20.0);
    state.go_to(9);
    assert_eq!(state.page, 2);
    assert_eq!(state.scroll, (0.0, 0.0));
}

#[test]
fn a_fit_ends_the_zoom() {
    let mut state = state(3);
    state.zoom = 2.0;
    state.scroll = (5.0, 5.0);
    state.set_fit(Fit::Width);
    assert_eq!(state.fit, Fit::Width);
    assert_eq!(state.zoom, 1.0);
    assert_eq!(state.scroll, (0.0, 0.0));
}

#[test]
fn a_zoom_keeps_the_middle_of_the_view_and_stays_in_its_range() {
    let mut state = state(3);
    state.area = (100.0, 200.0);
    state.set_zoom(2.0);
    assert_eq!(state.zoom, 2.0);
    assert_eq!(state.scroll, (50.0, 100.0));
    state.set_zoom(3.0);
    assert_eq!(state.scroll, (100.0, 200.0));
    state.set_zoom(9.0);
    assert_eq!(state.zoom, 4.0);
    state.set_zoom(0.5);
    assert_eq!(state.zoom, 1.0);
}

#[test]
fn a_place_is_saved_once() {
    let mut state = state(5);
    assert_eq!(
        state.begin_save_position(),
        None,
        "the first page is no reading"
    );
    state.page = 2;
    assert_eq!(
        state.begin_save_position(),
        Some(SavePosition {
            library: library(),
            book: BookId(7),
            position: place(2),
        })
    );
    assert_eq!(state.saved, Some(place(2)));
    assert_eq!(state.begin_save_position(), None);
}

#[test]
fn the_close_stores_the_place_whose_store_failed() {
    let mut state = state(5);
    state.page = 2;
    assert!(state.begin_save_position().is_some());
    assert_eq!(state.begin_save_position(), None, "no frame tries again");
    assert_eq!(state.close_request().position, Some(place(2)));
    state.position_stored(&place(2));
    assert_eq!(state.close_request().position, None);
}

#[test]
fn the_end_of_the_app_takes_the_last_place_one_time() {
    let mut state = state(5);
    state.page = 2;
    assert!(state.begin_save_position().is_some());
    let last = state.place_at_end().expect("the store has no reply");
    assert_eq!(last.place.position, place(2));
    assert!(state.place_at_end().is_none(), "the second end of a quit");
    state.page = 3;
    state.private = true;
    assert!(state.place_at_end().is_none(), "private reading");
}

#[test]
fn private_reading_and_a_file_save_no_place() {
    let mut state = state(5);
    state.page = 2;
    state.private = true;
    assert_eq!(state.begin_save_position(), None);
    assert_eq!(state.close_request().position, None);
    state.private = false;
    state.source = Source::File(FileId(4));
    assert_eq!(state.begin_save_position(), None);
    assert_eq!(state.saved, None);
}

#[test]
fn a_close_stores_the_place_and_drops_the_copy_of_an_added_file() {
    let mut state = state(5);
    state.page = 3;
    state.spent_file = Some(FileId(4));
    assert_eq!(
        state.close_request(),
        CloseRequest {
            source: Source::Library(library()),
            book: BookId(7),
            added: None,
            position: Some(place(3)),
            adding: false,
            spent: Some(FileId(4)),
        }
    );
}

#[test]
fn the_time_left_is_asked_once_for_each_page() {
    let mut state = state(5);
    let request = state.begin_time_left().expect("the first page asks");
    assert_eq!(request.page, 0);
    assert_eq!(request.position, place(0));
    assert_eq!(state.begin_time_left(), None);
    state.page = 1;
    assert!(state.begin_time_left().is_some());
    state.apply_time_left(Some(TimeLeft::default()), 0);
    assert_eq!(state.time_left, None, "an answer for another page is late");
    state.apply_time_left(Some(TimeLeft::default()), 1);
    assert_eq!(state.time_left, Some(TimeLeft::default()));
}

#[test]
fn a_file_and_private_reading_ask_no_time_left() {
    let mut state = state(5);
    state.source = Source::File(FileId(4));
    assert_eq!(state.begin_time_left(), None);
    assert_eq!(state.time_left_for, Some(0), "the page is asked for");
    let mut state = self::state(5);
    state.private = true;
    assert_eq!(state.begin_time_left(), None);
    assert_eq!(state.time_left_for, None);
}

#[test]
fn the_pages_around_a_spread_extract_and_a_failed_page_extracts_again_on_a_new_spread() {
    let mut state = state(10);
    let spread = Spread { first: 4, last: 4 };
    state.files.insert(1, Err("broken".into()));
    state.files.insert(2, Ok(PathBuf::from("/p2.jpg")));
    assert_eq!(state.pages_around(spread), 2..=6);
    assert!(!state.files.contains_key(&1));
    assert!(state.files.contains_key(&2));
    state.files.insert(1, Err("broken".into()));
    assert_eq!(state.pages_around(spread), 2..=6);
    assert!(
        state.files.contains_key(&1),
        "the same spread keeps the failure"
    );
    assert_eq!(state.pages_around(Spread { first: 9, last: 9 }), 7..=9);
}

#[test]
fn a_failed_page_keeps_its_reason() {
    let mut state = state(3);
    assert!(state.begin_load_page(0).is_some());
    assert!(!state.pages_ready());
    state.apply_page(0, Err(ApiError::invalid("The image is damaged.")));
    assert!(state.page_failed(0));
    assert_eq!(
        state.files.get(&0),
        Some(&Err("The image is damaged.".to_owned()))
    );
    assert!(state.pages_ready());
}

#[test]
fn the_top_bar_names_the_series_and_the_number() {
    let mut state = state(3);
    assert_eq!(state.series_title(), None);
    state.comic.series = Some(SeriesRef {
        name: "Lanterns".into(),
        index: 2.0,
    });
    assert_eq!(state.series_title().as_deref(), Some("Lanterns · #2"));
}

#[test]
fn an_added_file_keeps_its_place_if_the_book_reads_the_same_pages_and_has_no_stored_place() {
    let mut state = ComicState::new(Source::File(FileId(4)), comic(5), ReaderSettings::default());
    state.file = Some(OutsideFile::new(
        FileId(4),
        PathBuf::from("/copy.cbz"),
        Vec::new(),
    ));
    state.private = true;
    state.page = 3;
    assert!(!state.attach(library(), comic(6), false));
    assert!(state.file.is_some());
    let mut read = comic(5);
    read.position = Some(place(1));
    assert!(!state.attach(library(), read, false));
    assert!(state.file.is_some());
    assert!(state.attach(library(), comic(5), false));
    assert_eq!(state.source, Source::Library(library()));
    assert_eq!(state.spent_file, Some(FileId(4)));
    assert!(state.file.is_none());
    assert!(!state.private);
    assert_eq!(state.page, 3);
    assert_eq!(state.saved, None);
    assert!(state.shows_book(&library(), BookId(7)));
    assert!(!state.shows_book(&LibraryId("work".into()), BookId(7)));
    assert!(!state.shows_book(&library(), BookId(8)));
    assert!(!state.shows_file(FileId(4)));
}

fn adding_at(page: usize) -> ComicState {
    let file = OutsideFile::new(FileId(4), PathBuf::from("/copy.cbz"), Vec::new());
    file.place.begin(true);
    let mut state = ComicState::for_file(file, comic(5), ReaderSettings::default());
    assert!(state.start_add());
    state.page = page;
    state
}

#[test]
fn the_first_page_replaces_the_place_where_an_earlier_reader_left_the_file() {
    for private in [false, true] {
        let mut state = adding_at(3);
        assert_eq!(state.close_request().added, None, "no library has the file");
        state.page = 0;
        assert!(state.attach(library(), comic(5), private));
        assert_eq!(state.close_request().position, (!private).then(|| place(0)));
        assert_eq!(state.begin_save_position(), None);
        state.page = 2;
        let saved = state.begin_save_position().map(|save| save.position);
        assert_eq!(saved, (!private).then(|| place(2)));
    }
    let mut unread = adding_at(0);
    assert!(unread.attach(library(), comic(5), false));
    assert_eq!(unread.close_request().position, None, "no page turned");
}

#[test]
fn a_comic_that_the_user_only_opened_gives_no_place() {
    let target = crate::book::BookTarget {
        library: library(),
        book: BookId(7),
    };
    for closes_first in [true, false] {
        let state = adding_at(0);
        let add = state.file.as_ref().expect("the file").place.clone();
        if closes_first {
            assert_eq!(state.close_request().added, None);
        }
        assert_eq!(add.added(target.clone(), true), None);
        assert_eq!(state.close_request().added, None);
    }
}

#[test]
fn a_page_that_the_user_turns_back_to_during_the_add_is_the_last_place() {
    let target = crate::book::BookTarget {
        library: library(),
        book: BookId(7),
    };
    for back_to in [0, 2] {
        let mut state = adding_at(2);
        for page in [2, 4, back_to] {
            state.page = page;
            assert!(state.place_at_end().is_none(), "no library has the file");
        }
        let add = state.file.as_ref().expect("the file").place.clone();
        let last = add.added(target.clone(), true).expect("the place");
        assert_eq!(last.place.position, place(back_to));
    }
}

fn one(page: usize) -> Spread {
    Spread {
        first: page,
        last: page,
    }
}

#[test]
fn the_footer_shows_the_pages_the_percent_and_the_time_left() {
    let mut state = state(10);
    state.page = 4;
    let footer = state.footer(Some(one(4)), None);
    assert_eq!(footer.percent, 40.0);
    assert_eq!(footer.percent_text, "40%");
    assert_eq!(footer.page_line.as_deref(), Some("p. 5 of 10"));
    assert_eq!(footer.spoken_place, "Page 5 of 10, 40%");
    assert_eq!(footer.end, FooterEnd::Text(None));
    assert_eq!(state.footer(None, None).page_line, None);
    assert_eq!(
        state
            .footer(Some(Spread { first: 4, last: 5 }), None)
            .spoken_place,
        "Pages 5 to 6 of 10, 40%"
    );

    state.time_left = Some(TimeLeft {
        book_seconds: Some(600),
        ..TimeLeft::default()
    });
    assert_eq!(
        state.footer(Some(one(4)), None).end,
        FooterEnd::Text(Some("10 min left".to_owned()))
    );
}

#[test]
fn a_drag_on_the_track_shows_the_page_under_the_pointer() {
    let mut state = state(10);
    let footer = state.footer(Some(one(0)), Some(0.55));
    assert_eq!(footer.page_line.as_deref(), Some("p. 6 of 10"));
    assert_eq!(footer.spoken_place, "Page 6 of 10, 50%");
    assert_eq!(footer.percent, 50.0);
    assert_eq!(footer.percent_text, "50%");
    state.comic.direction = ReadingDirection::RightToLeft;
    assert_eq!(
        state.footer(None, Some(0.55)).page_line.as_deref(),
        Some("p. 5 of 10")
    );
}

#[test]
fn the_end_of_the_footer_names_the_file_or_the_saved_place_in_private_reading() {
    let mut state = state(10);
    state.time_left = Some(TimeLeft {
        book_seconds: Some(600),
        ..TimeLeft::default()
    });
    state.private = true;
    assert_eq!(
        state.footer(None, None).end,
        FooterEnd::SavedPlace {
            saved: false,
            page: None
        }
    );
    state.comic.position = Some(place(3));
    assert_eq!(
        state.footer(None, None).end,
        FooterEnd::SavedPlace {
            saved: true,
            page: Some(4)
        }
    );
    state.file = Some(OutsideFile::new(
        FileId(4),
        PathBuf::from("/cache/copy.cbz"),
        Vec::new(),
    ));
    assert_eq!(
        state.footer(None, None).end,
        FooterEnd::Text(Some("Your place is not saved".to_owned()))
    );
}

#[test]
fn the_turn_buttons_leave_out_the_ends_and_a_narrow_area() {
    let mut state = state(3);
    state.settings.always_one_page = true;
    assert!(state.turn_buttons(one(1)).is_empty(), "the area is narrow");
    state.area = (1280.0, 800.0);
    let previous = |left| TurnButton { left, next: false };
    let next = |left| TurnButton { left, next: true };
    assert_eq!(state.turn_buttons(one(0)), [next(false)]);
    assert_eq!(state.turn_buttons(one(1)), [previous(true), next(false)]);
    assert_eq!(state.turn_buttons(one(2)), [previous(true)]);

    state.comic.direction = ReadingDirection::RightToLeft;
    assert_eq!(state.turn_buttons(one(0)), [next(true)]);
    assert_eq!(state.turn_buttons(one(1)), [next(true), previous(false)]);
    assert_eq!(state.turn_buttons(one(2)), [previous(false)]);
}

#[test]
fn a_file_outside_every_library_reads_privately() {
    let file = OutsideFile::new(FileId(4), PathBuf::from("/copy.cbz"), Vec::new());
    let state = ComicState::for_file(file, comic(5), ReaderSettings::default());
    assert_eq!(state.source, Source::File(FileId(4)));
    assert_eq!(state.file.as_ref().map(|f| f.id), Some(FileId(4)));
    assert!(state.private);
    assert!(state.shows_file(FileId(4)));
}

#[test]
fn a_comic_of_a_library_reads_privately_only_if_asked() {
    let state = ComicState::for_library(library(), comic(5), ReaderSettings::default(), false);
    assert_eq!(state.source, Source::Library(library()));
    assert!(state.file.is_none());
    assert!(!state.private);
    let state = ComicState::for_library(library(), comic(5), ReaderSettings::default(), true);
    assert!(state.private);
}

#[test]
fn an_add_starts_once_and_only_for_a_file() {
    let mut book = state(5);
    assert!(!book.start_add());
    let file = OutsideFile::new(FileId(4), PathBuf::from("/copy.cbz"), Vec::new());
    let mut state = ComicState::for_file(file, comic(5), ReaderSettings::default());
    if let Some(file) = &mut state.file {
        file.menu = true;
    }
    assert!(state.start_add());
    assert!(state.file.as_ref().is_some_and(|f| f.adding && !f.menu));
    assert!(!state.start_add());
    state.set_adding(false);
    assert!(state.start_add());
}

fn panned(fit: Fit, zoom: f32) -> ComicState {
    let mut state = state(3);
    state.area = (900.0, 800.0);
    state.set_fit(fit);
    state.zoom = zoom;
    state
}

#[test]
fn a_page_that_fits_takes_no_scroll() {
    let mut state = panned(Fit::Page, 1.0);
    assert!(!state.pans());
    assert_eq!(state.scroll_pages(10.0, 10.0, false), Pan::Fits);
    assert_eq!(state.scroll, (0.0, 0.0));
    assert!(!state.scroll_down_by(80.0));
    assert_eq!(state.scroll, (0.0, 0.0));
}

#[test]
fn a_tall_page_moves_up_and_down_and_a_swipe_to_the_side_still_turns() {
    let mut state = panned(Fit::Width, 1.0);
    assert!(state.pans());
    assert_eq!(
        state.scroll_pages(0.0, -50.0, false),
        Pan::Moved { swipe: false }
    );
    assert_eq!(state.scroll, (0.0, 50.0));
    assert_eq!(
        state.scroll_pages(-80.0, 10.0, false),
        Pan::Moved { swipe: true }
    );
    assert_eq!(state.scroll, (0.0, 40.0));
    state.scroll_pages(0.0, -100_000.0, false);
    let max = state.frame(state.area).map(|f| f.max_scroll);
    assert_eq!(max.map(|m| m.0), Some(0.0));
    assert_eq!(Some(state.scroll.1), max.map(|m| m.1));
}

#[test]
fn a_scroll_with_the_platform_key_zooms() {
    use crate::reader::turn::SWIPE_DISTANCE;
    let mut state = panned(Fit::Page, 1.0);
    assert_eq!(state.scroll_pages(0.0, SWIPE_DISTANCE, true), Pan::Zoomed);
    assert!((state.zoom - 1.25).abs() < 1e-4, "{}", state.zoom);
    assert_eq!(state.scroll_pages(0.0, -SWIPE_DISTANCE, true), Pan::Zoomed);
    assert_eq!(state.zoom, 1.0);
    state.scroll_pages(0.0, 100.0 * SWIPE_DISTANCE, true);
    assert_eq!(state.zoom, 4.0);
    let mut tall = panned(Fit::Width, 1.0);
    assert_eq!(tall.scroll_pages(0.0, -SWIPE_DISTANCE, true), Pan::Zoomed);
    assert_eq!(tall.zoom, 1.0);
    assert_eq!(tall.scroll, (0.0, 0.0));
}

#[test]
fn a_zoomed_page_takes_every_scroll() {
    let mut state = panned(Fit::Page, 2.0);
    assert_eq!(
        state.scroll_pages(-80.0, -10.0, false),
        Pan::Moved { swipe: false }
    );
    assert_eq!(state.scroll, (80.0, 10.0));
    state.scroll_pages(1000.0, 1000.0, false);
    assert_eq!(state.scroll, (0.0, 0.0));
}

#[test]
fn a_drag_moves_the_view_the_other_way_inside_the_frame() {
    let mut empty = state(0);
    assert!(!empty.drag_pages(-30.0, -40.0));
    assert!(!empty.scroll_down_by(80.0));
    let mut state = panned(Fit::Page, 2.0);
    assert!(state.drag_pages(-30.0, -40.0));
    assert_eq!(state.scroll, (30.0, 40.0));
    assert!(state.drag_pages(1000.0, 1000.0));
    assert_eq!(state.scroll, (0.0, 0.0));
}

#[test]
fn the_arrow_keys_move_a_tall_page_inside_the_frame() {
    let mut state = panned(Fit::Width, 1.0);
    assert!(state.scroll_down_by(80.0));
    assert_eq!(state.scroll, (0.0, 80.0));
    assert!(state.scroll_down_by(-1000.0));
    assert_eq!(state.scroll, (0.0, 0.0));
}

#[test]
fn the_scroll_stays_inside_the_frame() {
    let mut state = panned(Fit::Width, 1.0);
    state.scroll = (-5.0, 100_000.0);
    let Some(frame) = state.frame(state.area) else {
        panic!("a spread shows");
    };
    state.clamp_scroll(&frame);
    // The page is 900 - 2 x 72 px wide and 1.5 times as high, with 16 px above and below it.
    assert_eq!(state.scroll, (0.0, 756.0 * 1.5 + 32.0 - 800.0));
}

#[test]
fn the_side_thirds_are_the_thirds_of_the_pages_that_show() {
    let mut state = state(3);
    state.area = (1800.0, 800.0);
    state.set_fit(Fit::Page);
    let Some(frame) = state.frame(state.area) else {
        panic!("a spread shows");
    };
    let (Some(first), Some(last)) = (frame.pages.first(), frame.pages.last()) else {
        panic!("a page shows");
    };
    let (left, right) = (first.x, last.x + last.width);
    let width = right - left;
    assert!(
        width < 1800.0 * 2.0 / 3.0,
        "the pages are narrower: {width}"
    );
    assert_eq!(state.side_click(left + width * 0.8), Some(1));
    assert_eq!(state.side_click(left + width * 0.2), Some(-1));
    assert_eq!(state.side_click(left + width * 0.5), None);
    assert_eq!(
        state.side_click(right + 20.0),
        Some(1),
        "the ground at the right"
    );
    assert_eq!(
        state.side_click(left - 20.0),
        Some(-1),
        "the ground at the left"
    );
}

#[test]
fn a_click_in_a_side_third_turns_to_that_side() {
    let mut state = panned(Fit::Page, 1.0);
    assert_eq!(state.side_click(100.0), Some(-1));
    assert_eq!(state.side_click(450.0), None);
    assert_eq!(state.side_click(800.0), Some(1));
    state.comic.direction = ReadingDirection::RightToLeft;
    assert_eq!(state.side_click(100.0), Some(1));
    assert_eq!(state.side_click(800.0), Some(-1));
    state.settings.turn_on_side_click = false;
    assert_eq!(state.side_click(100.0), None);
    assert_eq!(state.side_click(800.0), None);
}

#[test]
fn the_second_click_of_a_double_click_does_not_turn() {
    let state = panned(Fit::Page, 1.0);
    assert_eq!(state.side_turn(800.0, 1), Some(1));
    assert_eq!(state.side_turn(800.0, 2), None);
    assert_eq!(state.side_turn(100.0, 3), None);
}

#[test]
fn one_escape_closes_the_file_menu_then_the_bookmarks_then_the_reader() {
    let file = OutsideFile::new(FileId(4), PathBuf::from("/copy.cbz"), Vec::new());
    let mut file_state = ComicState::for_file(file, comic(5), ReaderSettings::default());
    assert_eq!(file_state.escape_target(), ComicEscape::Reader);
    file_state.marks.open = true;
    assert_eq!(file_state.escape_target(), ComicEscape::Bookmarks);
    if let Some(file) = &mut file_state.file {
        file.menu = true;
    }
    assert_eq!(file_state.escape_target(), ComicEscape::FileMenu);

    let mut book = state(5);
    book.marks.open = true;
    assert_eq!(book.escape_target(), ComicEscape::Bookmarks);
}
