use super::*;

const HEIGHT: f32 = 800.0;
const BARS: (f32, f32) = (52.0, 62.0);

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn on() -> (FullScreen, Instant) {
    let mut full = FullScreen::default();
    assert_eq!(full.toggle(false), WindowChange::Toggle);
    (full, Instant::now())
}

#[test]
fn outside_full_screen_the_bars_show_and_the_pointer_changes_nothing() {
    let mut full = FullScreen::default();
    let now = Instant::now();
    assert!(full.shows_top() && full.shows_bottom());
    assert!(!full.pointer(400.0, HEIGHT, BARS, now));
    assert!(!full.tick(now + POINTER_REST));
    assert!(!full.pointer_hidden());
    assert_eq!(full.deadline(), None);
}

#[test]
fn full_screen_hides_both_bars() {
    let (full, _) = on();
    assert!(full.on());
    assert!(!full.shows_top());
    assert!(!full.shows_bottom());
}

#[test]
fn the_top_edge_shows_the_top_bar_alone() {
    let (mut full, now) = on();
    assert!(full.pointer(3.0, HEIGHT, BARS, now));
    assert!(full.shows_top());
    assert!(!full.shows_bottom());
}

#[test]
fn the_bottom_edge_shows_the_footer_alone() {
    let (mut full, now) = on();
    assert!(full.pointer(HEIGHT - 2.0, HEIGHT, BARS, now));
    assert!(full.shows_bottom());
    assert!(!full.shows_top());
}

#[test]
fn the_pointer_over_the_page_shows_no_bar() {
    let (mut full, now) = on();
    // Over the room of the top bar, but not at the edge: the bar stays hidden.
    assert!(!full.pointer(30.0, HEIGHT, BARS, now));
    assert!(!full.shows_top());
}

#[test]
fn a_bar_stays_while_the_pointer_is_over_it() {
    let (mut full, now) = on();
    full.pointer(0.0, HEIGHT, BARS, now);
    full.pointer(40.0, HEIGHT, BARS, now + ms(100));
    assert_eq!(full.deadline(), Some(now + ms(100) + POINTER_REST));
    assert!(!full.tick(now + ms(100) + HIDE_AFTER));
    assert!(full.shows_top());
}

#[test]
fn a_bar_hides_after_the_pointer_leaves_it() {
    let (mut full, now) = on();
    full.pointer(0.0, HEIGHT, BARS, now);
    let left = now + ms(200);
    full.pointer(300.0, HEIGHT, BARS, left);
    assert_eq!(full.deadline(), Some(left + HIDE_AFTER));
    assert!(!full.tick(left + HIDE_AFTER - ms(1)));
    assert!(full.shows_top());
    assert!(full.tick(left + HIDE_AFTER));
    assert!(!full.shows_top());
}

#[test]
fn a_bar_that_the_pointer_comes_back_to_stays() {
    let (mut full, now) = on();
    full.pointer(0.0, HEIGHT, BARS, now);
    full.pointer(300.0, HEIGHT, BARS, now + ms(100));
    full.pointer(20.0, HEIGHT, BARS, now + ms(300));
    assert!(!full.tick(now + ms(100) + HIDE_AFTER));
    assert!(full.shows_top());
}

#[test]
fn a_held_bar_shows_and_stays() {
    let (mut full, now) = on();
    assert!(full.hold(true, false, now));
    assert!(full.shows_top());
    full.pointer(400.0, HEIGHT, BARS, now);
    assert!(!full.tick(now + HIDE_AFTER * 4));
    assert!(full.shows_top());
    assert!(!full.shows_bottom());
}

#[test]
fn a_bar_hides_after_its_hold_ends() {
    let (mut full, now) = on();
    full.pointer(400.0, HEIGHT, BARS, now);
    full.hold(false, true, now);
    assert!(full.shows_bottom());
    let closed = now + ms(500);
    full.hold(false, false, closed);
    assert!(full.shows_bottom());
    assert!(full.tick(closed + HIDE_AFTER));
    assert!(!full.shows_bottom());
}

#[test]
fn a_bar_under_the_pointer_stays_after_its_hold_ends() {
    let (mut full, now) = on();
    full.pointer(HEIGHT - 30.0, HEIGHT, BARS, now);
    full.hold(false, true, now);
    full.hold(false, false, now + ms(100));
    assert!(!full.tick(now + ms(100) + HIDE_AFTER));
    assert!(full.shows_bottom());
}

#[test]
fn the_pointer_hides_when_it_rests_over_the_page() {
    let (mut full, now) = on();
    full.pointer(400.0, HEIGHT, BARS, now);
    assert_eq!(full.deadline(), Some(now + POINTER_REST));
    assert!(!full.tick(now + POINTER_REST - ms(1)));
    assert!(!full.pointer_hidden());
    assert!(full.tick(now + POINTER_REST));
    assert!(full.pointer_hidden());
    assert_eq!(full.deadline(), None);
    // A move shows it again.
    assert!(full.pointer(401.0, HEIGHT, BARS, now + POINTER_REST * 2));
    assert!(!full.pointer_hidden());
}

#[test]
fn the_pointer_stays_over_a_bar_that_shows() {
    let (mut full, now) = on();
    full.pointer(0.0, HEIGHT, BARS, now);
    full.tick(now + POINTER_REST);
    assert!(!full.pointer_hidden());
    assert!(full.shows_top());
}

#[test]
fn leaving_toggles_the_window_that_the_reader_made_full() {
    let (mut full, _) = on();
    assert!(!full.follow_window(true));
    assert_eq!(full.leave(true), WindowChange::Toggle);
    assert!(!full.on());
    assert!(full.shows_top() && full.shows_bottom());
}

#[test]
fn a_window_that_was_full_stays_full() {
    let mut full = FullScreen::default();
    assert_eq!(full.toggle(true), WindowChange::Keep);
    assert!(full.on());
    assert_eq!(full.toggle(true), WindowChange::Keep);
    assert!(!full.on());
}

#[test]
fn the_mode_waits_for_the_window_to_become_full() {
    let (mut full, _) = on();
    // The window animates into full screen: it is not full in the first frames.
    assert!(!full.follow_window(false));
    assert!(full.on());
    assert!(!full.follow_window(true));
    assert!(full.on());
}

#[test]
fn the_system_leaving_full_screen_ends_the_mode() {
    let (mut full, _) = on();
    full.follow_window(true);
    assert!(full.follow_window(false));
    assert!(!full.on());
    // The window is no longer full screen: nothing to toggle.
    assert_eq!(full.leave(false), WindowChange::Keep);
}

#[test]
fn the_full_screen_of_the_system_starts_the_mode() {
    let mut full = FullScreen::default();
    assert!(!full.follow_window(false));
    assert!(full.follow_window(true));
    assert!(full.on());
    assert!(!full.shows_top() && !full.shows_bottom());
    // The end of the mode ends the full screen of the window.
    assert_eq!(full.leave(true), WindowChange::Toggle);
    // The window animates out of full screen: the mode does not start again.
    assert!(!full.follow_window(true));
    assert!(!full.follow_window(false));
    assert!(!full.on());
}

#[test]
fn a_window_full_at_the_first_frame_keeps_the_bars() {
    let mut full = FullScreen::default();
    assert!(!full.follow_window(true));
    assert!(!full.on());
    // The button hides the bars, and Escape keeps the window full.
    assert_eq!(full.toggle(true), WindowChange::Keep);
    assert_eq!(full.leave(true), WindowChange::Keep);
    assert!(!full.follow_window(true));
    assert!(!full.on());
}

#[test]
fn the_mode_that_the_system_ended_starts_again_with_the_system() {
    let mut full = FullScreen::default();
    full.follow_window(false);
    full.follow_window(true);
    assert!(full.follow_window(false));
    assert!(!full.on());
    assert!(full.follow_window(true));
    assert!(full.on());
}

#[test]
fn a_new_mode_starts_with_hidden_bars() {
    let (mut full, now) = on();
    full.pointer(0.0, HEIGHT, BARS, now);
    full.leave(true);
    full.toggle(false);
    assert!(!full.shows_top());
}
