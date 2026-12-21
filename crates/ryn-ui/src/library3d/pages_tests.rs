use super::*;

fn opens(t: f64) -> bool {
    t >= 1.0
}

/// Plays a read in frames of 1/60 s up to `until` seconds of real time; `ready` says
/// when the pages come (`give`) and when their texture is ready.
fn play(pages: &mut Pages, until: f64, give_at: Option<f64>, ready_at: f64) -> f64 {
    let dt = 1.0 / 60.0;
    let (mut clock, mut time) = (0.0, 0.0);
    while clock < until {
        if give_at.is_some_and(|g| clock >= g) {
            pages.give(0.4, opens(time));
        }
        time = pages.advance(opens, time, dt, clock >= ready_at);
        clock += dt;
    }
    time
}

#[test]
fn pages_that_come_before_the_cover_opens_show_and_the_read_does_not_wait() {
    let mut pages = Pages::of_read(true);
    let time = play(&mut pages, 2.0, Some(0.5), 0.55);
    assert!((time - 2.0).abs() < 0.02, "{time}");
    assert_eq!(pages, Pages::Shown { share: 0.4 });
    assert_eq!(pages.share(), 0.4);
}

#[test]
fn the_cover_waits_for_late_pages_at_most_half_a_second() {
    // The pages come 0.3 s after the cover would open: the read is 0.3 s late.
    let mut pages = Pages::of_read(true);
    let time = play(&mut pages, 2.0, Some(1.3), 1.32);
    assert!((time - 1.66).abs() < 0.05, "{time}");
    assert_eq!(pages.share(), 0.4);
    // The pages never come: the cover opens after the wait, on the made-up page.
    let mut pages = Pages::of_read(true);
    let time = play(&mut pages, 2.0, None, 9.0);
    assert!((time - 1.5).abs() < 0.05, "{time}");
    assert_eq!(pages, Pages::Late);
    assert_eq!(pages.share(), 0.0);
}

#[test]
fn pages_that_come_after_the_wait_do_not_change_the_open_book() {
    let mut pages = Pages::of_read(true);
    let _ = play(&mut pages, 2.0, Some(1.8), 1.8);
    assert_eq!(pages, Pages::Late);
    assert_eq!(pages.share(), 0.0);
    let mut pages = Pages::Waiting { waited: 0.0 };
    assert!(!pages.give(0.4, true));
    assert_eq!(pages.share(), 0.0);
}

#[test]
fn a_read_without_a_reader_does_not_wait() {
    let mut pages = Pages::of_read(false);
    let time = play(&mut pages, 2.0, None, 9.0);
    assert!((time - 2.0).abs() < 0.02, "{time}");
    let mut failed = Pages::of_read(true);
    failed.fail();
    let time = play(&mut failed, 2.0, None, 9.0);
    assert!((time - 2.0).abs() < 0.02, "{time}");
}
