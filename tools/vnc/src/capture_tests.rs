use super::*;

#[test]
fn a_linux_start_sets_the_capture_variables_and_the_extra_ones() {
    let extra = vec![
        "LANG=ta_IN.UTF-8".to_owned(),
        "LANGUAGE=ta_IN:ta".to_owned(),
    ];
    let command = start_command("light library", "1-0", true, &extra);
    assert!(command.contains("systemd-run --user --unit=ryn-capture-1-0 --collect"));
    assert!(command.contains("--setenv=RYN_CAPTURE=1"));
    assert!(command.contains("--setenv=LANG=ta_IN.UTF-8 --setenv=LANGUAGE=ta_IN:ta "));
    assert!(command.contains("/tmp/ryn-capture light library"));
}

#[test]
fn without_extra_variables_the_linux_start_is_as_before() {
    let command = start_command("dark reader", "2-3", true, &[]);
    assert!(!command.contains("LANG"));
    assert!(command.contains("--setenv=RYN_COMIC_PAGES=/tmp/comic-pages bash -c"));
}

/// The covers of the sample books are in the capture binary
/// (`crates/ryn-ui/tests/capture/covers.rs`): no start names a folder of covers, so a
/// capture cannot show another picture.
#[test]
fn no_start_names_a_folder_of_covers() {
    for linux in [true, false] {
        let command = start_command("light library", "1-0", linux, &[]);
        assert!(!command.contains("COVERS"), "{command}");
        assert!(command.contains("/tmp/ryn-capture light library"));
    }
}

#[test]
fn the_extra_variables_are_the_words_of_ryn_capture_setenv() {
    assert_eq!(
        extra_env(Some(" LANG=de_DE.UTF-8  LC_ALL=de_DE.UTF-8 ")),
        ["LANG=de_DE.UTF-8", "LC_ALL=de_DE.UTF-8"]
    );
    assert!(extra_env(None).is_empty());
    // A word without `=` is no variable.
    assert_eq!(extra_env(Some("LANG=x junk")), ["LANG=x"]);
}

#[test]
fn a_binary_that_does_not_know_the_screen_is_a_stop_for_every_attempt() {
    let log = "\nthread 'main' (22584) panicked at crates/ryn-ui/tests/capture.rs:4865:34:\n\
               unknown screen service-done\n\
               note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n";
    let reason = binary_cannot_show(log).expect("a stop");
    assert!(reason.contains("unknown screen service-done"), "{reason}");
    assert!(reason.contains("build"), "{reason}");
}

#[test]
fn a_binary_that_starts_or_shows_its_bounds_is_no_stop() {
    assert_eq!(binary_cannot_show(""), None);
    assert_eq!(
        binary_cannot_show("DISPLAY 1600 1200\nCONTENT 0 0 1280 800\n"),
        None
    );
    // Another failure can go away with a new attempt.
    assert_eq!(
        binary_cannot_show("thread 'main' panicked at src/x.rs:1:1:\nno display\n"),
        None
    );
}

fn screen(colour: [u8; 3]) -> RgbImage {
    RgbImage::from_pixel(64, 40, image::Rgb(colour))
}

/// The pointer of the system: some pixels of another colour at the same place.
fn with_pointer(mut image: RgbImage, pixels: u32) -> RgbImage {
    for i in 0..pixels {
        image.put_pixel(i % 20, i / 20, image::Rgb([0, 0, 0]));
    }
    image
}

#[test]
fn two_shots_differ_in_the_pixels_that_differ() {
    let desktop = screen([90, 30, 60]);
    assert_eq!(differing_pixels(&desktop, &desktop), 0);
    assert_eq!(
        differing_pixels(&desktop, &with_pointer(desktop.clone(), 58)),
        58
    );
    let other_size = RgbImage::new(10, 10);
    assert_eq!(differing_pixels(&desktop, &other_size), usize::MAX);
}

/// `edit-fetched` and `health-missing-none` of 2026-12-02 showed the desktop, and
/// `library-sort-author` showed `library-on-device` but for the pointer: the shot still
/// showed the frame from before the start of the binary.
#[test]
fn a_shot_that_still_shows_the_frame_before_the_start_is_stale() {
    let before = screen([90, 30, 60]);
    assert_eq!(judge(&before, None, &before), Shot::Stale);
    let pointer_moved = with_pointer(before.clone(), 58);
    assert_eq!(judge(&before, Some(&before), &pointer_moved), Shot::Stale);
}

#[test]
fn the_new_window_is_ready_when_the_next_shot_shows_the_same() {
    let before = screen([90, 30, 60]);
    let window = screen([250, 250, 250]);
    // The first shot of the window has nothing to compare with.
    assert_eq!(judge(&before, None, &window), Shot::Moving);
    // The frame before the start in the shot before: the window just came.
    assert_eq!(judge(&before, Some(&before), &window), Shot::Moving);
    assert_eq!(judge(&before, Some(&window), &window), Shot::Ready);
    // A caret that blinks or the pointer does not keep the window from being ready.
    let caret = with_pointer(window.clone(), 18);
    assert_eq!(judge(&before, Some(&window), &caret), Shot::Ready);
}

#[test]
fn the_stop_waits_until_the_binary_of_the_screen_before_is_gone() {
    assert!(STOP_BINARY.starts_with("pkill -x ryn-capture;"));
    assert!(STOP_BINARY.contains("pgrep -x ryn-capture"));
    assert!(STOP_BINARY.contains("pkill -9 -x ryn-capture"));
    assert!(STOP_BINARY.contains("rm -f /tmp/capture.log"));
}

#[test]
fn the_serving_binary_starts_once_with_the_control_file() {
    let command = start_command(&serve_arguments(), "7-0", true, &[]);
    assert!(command.contains("--unit=ryn-capture-7-0"), "{command}");
    assert!(
        command.contains("/tmp/ryn-capture --serve /tmp/capture.next >/tmp/capture.log 2>&1"),
        "{command}"
    );
}

#[test]
fn a_request_replaces_the_control_file_whole() {
    assert_eq!(
        show_request(3, "dark", "library-larger"),
        "show 3 dark library-larger"
    );
    assert_eq!(clear_request(4), "clear 4");
    let write = write_control("show 3 dark library-larger");
    // The binary reads the file each 100 ms: a rename gives it the old line or the new
    // one, never half a line.
    assert!(
        write.starts_with("printf '%s\\n' 'show 3 dark library-larger' >/tmp/capture.next.new"),
        "{write}"
    );
    assert!(
        write.contains("mv -f /tmp/capture.next.new /tmp/capture.next"),
        "{write}"
    );
}

#[test]
fn the_wait_ends_at_a_marker_or_when_the_binary_is_gone() {
    let wait = wait_for_markers(&["READY 3".into(), "RESTART 3".into()]);
    assert!(
        wait.contains("grep -qxF -e 'READY 3' -e 'RESTART 3' /tmp/capture.log"),
        "{wait}"
    );
    assert!(wait.contains("pgrep -x ryn-capture"), "{wait}");
    // The log comes back for the outcome.
    assert!(
        wait.ends_with("cat /tmp/capture.log 2>/dev/null; true"),
        "{wait}"
    );
}

/// The log of one process that showed two screens: the second has a Settings window over
/// the library window, and the window manager moved it once.
const TWO_SCREENS: &str = "SHOW 1 light library\n\
    DISPLAY 1600 1200\n\
    CONTENT 0 77 1280 800\n\
    READY 1\n\
    CLEARED 2\n\
    SHOW 2 light reader\n\
    DISPLAY 1600 1200\n\
    POPOVER 10 20 300 200\n\
    CONTENT 0 77 1280 800\n\
    CONTENT 300 200 700 500\n\
    CONTENT 0 77 1280 800\n\
    CONTENT 310 210 700 500\n\
    READY 2\n";

#[test]
fn a_ready_screen_gives_the_last_bounds_of_its_own_lines() {
    assert_eq!(
        outcome(TWO_SCREENS, 2),
        Outcome::Ready {
            display_width: 1600.0,
            bounds: (310.0, 210.0, 700.0, 500.0),
            popover: Some("POPOVER 10 20 300 200".into()),
        }
    );
    // The screen before has no popover: the line of the later screen is not its line.
    assert_eq!(
        outcome(TWO_SCREENS, 1),
        Outcome::Ready {
            display_width: 1600.0,
            bounds: (0.0, 77.0, 1280.0, 800.0),
            popover: None,
        }
    );
}

#[test]
fn the_bounds_of_the_screen_before_never_count() {
    // The binary has begun screen 3 but is not ready: the bounds of screen 2 are no
    // answer.
    let log = format!("{TWO_SCREENS}CLEARED 3\nSHOW 3 dark library\nDISPLAY 1600 1200\n");
    assert!(matches!(outcome(&log, 3), Outcome::NotReady(_)));
    assert!(matches!(outcome(TWO_SCREENS, 3), Outcome::NotReady(_)));
}

#[test]
fn a_process_that_must_end_before_the_screen_asks_for_a_restart() {
    let log = format!("{TWO_SCREENS}CLEARED 3\nRESTART 3\n");
    assert_eq!(outcome(&log, 3), Outcome::Restart);
}

#[test]
fn a_screen_that_the_binary_does_not_know_keeps_its_message() {
    let log = format!(
        "{TWO_SCREENS}CLEARED 3\nSHOW 3 dark nowhere\n\
         thread 'main' panicked at crates/ryn-ui/tests/capture.rs:6041:34:\n\
         unknown screen nowhere\n"
    );
    let Outcome::NotReady(message) = outcome(&log, 3) else {
        panic!("not ready");
    };
    assert!(binary_cannot_show(&message).is_some(), "{message}");
}

#[test]
fn one_guest_command_checks_the_session() {
    assert!(SESSION_SOUND.contains("pgrep -x gnome-shell"));
    assert!(SESSION_SOUND.contains("! pgrep -x gnome-session-f"));
    assert!(session_is_sound("sound\n"));
    assert!(!session_is_sound(""));
}

/// On 2026-12-04 two sessions of GNOME after a restart of gdm3 showed a black screen with
/// the pointer of X: no window ever came, and each screen failed after 15 s.
#[test]
fn a_black_screen_without_windows_is_a_failed_session() {
    let mut black = RgbImage::from_pixel(1600, 1200, image::Rgb([0, 0, 0]));
    for i in 0..20 {
        black.put_pixel(1150 + i, 720, image::Rgb([255, 255, 255]));
    }
    assert!(session_is_black(&black));
    // The desktop of GNOME has its wallpaper.
    let desktop = RgbImage::from_pixel(1600, 1200, image::Rgb([44, 0, 30]));
    assert!(!session_is_black(&desktop));
}

#[test]
fn the_pointer_waits_in_the_last_pixel_of_the_screen_outside_a_centred_window() {
    assert_eq!(parked_pointer(1600, 1200), (1599, 1199));
    let (x, y) = parked_pointer(1600, 1200);
    // The capture of 1280 x 800 in the middle of the screen of 1600 x 1200.
    assert!(x >= 160 + 1280 || y >= 200 + 800);
    assert_eq!(parked_pointer(0, 0), (0, 0));
}
