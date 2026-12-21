use super::*;

fn page(w: u32, h: u32) -> ComicPage {
    ComicPage {
        name: format!("{w}x{h}"),
        width: w,
        height: h,
        spread: w > h,
    }
}

fn pages(n: usize) -> Vec<ComicPage> {
    (0..n).map(|_| page(1000, 1500)).collect()
}

#[test]
fn the_footer_names_the_pages_and_the_time_left() {
    assert_eq!(page_line(Spread { first: 6, last: 6 }, 24), "p. 7 of 24");
    assert_eq!(
        page_line(
            Spread {
                first: 11,
                last: 12
            },
            24
        ),
        "pp. 12–13 of 24"
    );
    assert_eq!(time_left_text(Some(330)).as_deref(), Some("6 min left"));
    assert_eq!(
        time_left_text(Some(3900)).as_deref(),
        Some("1 h 5 min left")
    );
    assert_eq!(time_left_text(Some(0)), None);
}

#[test]
fn two_pages_fit_the_height_and_touch_at_the_spine() {
    let list = pages(6);
    let f = frame(
        &list,
        Spread { first: 1, last: 2 },
        ReadingDirection::LeftToRight,
        (1280.0, 694.0),
        false,
        Fit::Page,
        1.0,
        (0.0, 0.0),
    );
    let [a, b] = [f.pages[0], f.pages[1]];
    assert_eq!((a.page, b.page), (1, 2));
    assert_eq!(a.height, 694.0 - 32.0);
    assert_eq!(a.y, 16.0);
    assert!((a.width - 662.0 * 2.0 / 3.0).abs() < 0.01);
    assert_eq!(a.x + a.width, b.x);
    assert!((a.x - (1280.0 - 2.0 * a.width) / 2.0).abs() < 0.01);
    assert_eq!(f.max_scroll, (0.0, 0.0));
}

#[test]
fn a_manga_puts_the_earlier_page_at_the_right() {
    let f = frame(
        &pages(6),
        Spread { first: 1, last: 2 },
        ReadingDirection::RightToLeft,
        (1280.0, 694.0),
        false,
        Fit::Page,
        1.0,
        (0.0, 0.0),
    );
    assert_eq!((f.pages[0].page, f.pages[1].page), (2, 1));
}

#[test]
fn a_wide_spread_fits_the_width_of_the_box() {
    let list = vec![page(1000, 1500), page(4000, 1500)];
    let f = frame(
        &list,
        Spread { first: 1, last: 1 },
        ReadingDirection::LeftToRight,
        (1280.0, 694.0),
        false,
        Fit::Page,
        1.0,
        (0.0, 0.0),
    );
    assert!((f.pages[0].width - (1280.0 - 144.0)).abs() < 0.01);
}

#[test]
fn fit_width_scrolls_down_and_the_scroll_stops_at_the_end() {
    let list = pages(3);
    let at = |scroll| {
        frame(
            &list,
            Spread { first: 1, last: 1 },
            ReadingDirection::LeftToRight,
            (1280.0, 694.0),
            false,
            Fit::Width,
            1.0,
            (0.0, scroll),
        )
    };
    let top = at(0.0);
    let p = top.pages[0];
    assert_eq!(p.width, 1280.0 - 144.0);
    assert_eq!(p.y, 16.0);
    let height = p.height;
    assert_eq!(top.max_scroll.1, height + 32.0 - 694.0);
    let end = at(1e9);
    assert_eq!(end.pages[0].y + height + 16.0, 694.0);
}

#[test]
fn a_narrow_window_has_less_room_beside_the_page() {
    // A window of 900 px has the room of the reader for the turn buttons
    // (`ComicReaderOne`); a narrower one has 24 px at each side and no buttons.
    assert!(!narrow(900.0));
    assert!(!narrow(crate::reader::TURN_BUTTONS_WIDTH));
    assert!(narrow(crate::reader::TURN_BUTTONS_WIDTH - 1.0));
    let f = frame(
        &pages(2),
        Spread { first: 1, last: 1 },
        ReadingDirection::LeftToRight,
        (800.0, 694.0),
        narrow(800.0),
        Fit::Width,
        1.0,
        (0.0, 0.0),
    );
    assert_eq!(f.pages[0].width, 800.0 - 48.0);
}

#[test]
fn a_zoom_makes_the_spread_larger_and_lets_it_scroll_both_ways() {
    let f = frame(
        &pages(4),
        Spread { first: 1, last: 2 },
        ReadingDirection::LeftToRight,
        (1280.0, 694.0),
        false,
        Fit::Page,
        1.5,
        (40.0, 30.0),
    );
    assert_eq!(f.pages[0].height, 662.0 * 1.5);
    assert!(f.max_scroll.0 > 0.0 && f.max_scroll.1 > 0.0);
    assert_eq!(f.pages[0].x, 72.0 - 40.0);
    assert_eq!(f.pages[0].y, 16.0 - 30.0);
    assert_eq!(step_zoom(1.0, true), 1.25);
    assert_eq!(step_zoom(1.25, false), 1.0);
    assert_eq!(step_zoom(1.0, false), 1.0);
    assert_eq!(step_zoom(4.0, true), 4.0);
    assert_eq!(zoom_label(1.5), "150%");
}

#[test]
fn a_corrupt_page_takes_the_aspect_of_its_neighbour() {
    let mut list = pages(3);
    list[1] = ComicPage {
        name: "p02.jpg".into(),
        ..ComicPage::default()
    };
    list[2] = page(900, 1200);
    assert_eq!(aspect(&list, 1), 1000.0 / 1500.0);
    assert_eq!(aspect(&[ComicPage::default()], 0), DEFAULT_ASPECT);
}

#[test]
fn the_track_of_a_manga_fills_from_the_right() {
    assert_eq!(
        track_share(25.0, ReadingDirection::LeftToRight),
        (0.25, 0.25)
    );
    assert_eq!(
        track_share(25.0, ReadingDirection::RightToLeft),
        (0.25, 0.75)
    );
}

#[test]
fn the_scroll_is_clamped_to_the_frame() {
    assert_eq!(clamp_scroll((-5.0, 50.0), (100.0, 20.0)), (0.0, 20.0));
    assert_eq!(clamp_scroll((40.0, 10.0), (100.0, 20.0)), (40.0, 10.0));
    assert_eq!(clamp_scroll((40.0, 10.0), (0.0, 0.0)), (0.0, 0.0));
}
