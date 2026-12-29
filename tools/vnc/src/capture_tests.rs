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

#[test]
fn the_extra_variables_are_the_words_of_ryn_capture_setenv() {
    assert_eq!(
        extra_env(Some(" LANG=de_DE.UTF-8  LC_ALL=de_DE.UTF-8 ")),
        ["LANG=de_DE.UTF-8", "LC_ALL=de_DE.UTF-8"]
    );
    assert!(extra_env(None).is_empty());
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
    assert_eq!(
        binary_cannot_show("thread 'main' panicked at src/x.rs:1:1:\nno display\n"),
        None
    );
}

fn screen(colour: [u8; 3]) -> RgbImage {
    RgbImage::from_pixel(64, 40, image::Rgb(colour))
}

fn with_pointer(mut image: RgbImage, pixels: u32) -> RgbImage {
    for i in 0..pixels {
        image.put_pixel(i % 20, i / 20, image::Rgb([0, 0, 0]));
    }
    image
}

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
    assert_eq!(judge(&before, None, &window), Shot::Moving);
    assert_eq!(judge(&before, Some(&before), &window), Shot::Moving);
    assert_eq!(judge(&before, Some(&window), &window), Shot::Ready);
    let caret = with_pointer(window.clone(), 18);
    assert_eq!(judge(&before, Some(&window), &caret), Shot::Ready);
    let other_size = RgbImage::from_pixel(10, 10, image::Rgb([250, 250, 250]));
    assert_eq!(judge(&before, Some(&other_size), &window), Shot::Moving);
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
fn the_requests_are_those_of_the_serving_binary() {
    assert_eq!(
        show_request(3, "dark", "library-larger"),
        "show 3 dark library-larger"
    );
    assert_eq!(clear_request(4), "clear 4");
}

#[cfg(unix)]
#[test]
fn a_request_replaces_the_control_file_whole() {
    use std::io::Read;
    let dir = tempfile::tempdir().unwrap();
    let control = dir.path().join("capture.next");
    std::fs::write(&control, "show 2 light reader\n").unwrap();
    let mut reader = std::fs::File::open(&control).unwrap();
    in_the_guest(dir.path(), "", &write_control("show 3 dark library-larger"));
    let mut read = String::new();
    reader.read_to_string(&mut read).unwrap();
    assert_eq!(read, "show 2 light reader\n", "written over a reader");
    assert_eq!(
        std::fs::read_to_string(&control).unwrap(),
        "show 3 dark library-larger\n"
    );
}

/// Runs a command of the guest with `dir` in place of its `/tmp`.
#[cfg(unix)]
fn in_the_guest(dir: &Path, stubs: &str, command: &str) -> String {
    let tmp = format!("{}/", dir.display());
    let output = std::process::Command::new("sh")
        .args(["-c", &format!("{stubs}\n{command}").replace("/tmp/", &tmp)])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[cfg(unix)]
#[test]
fn the_wait_ends_at_a_marker_or_when_the_binary_is_gone() {
    let wait = wait_for_markers(&["READY 3".into(), "RESTART 3".into()]);
    let wait_with = |log: &str, runs: bool| {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("capture.log"), log).unwrap();
        let stubs = format!(
            "pgrep() {{ {runs}; }}\n\
             sleep() {{ echo pause; pauses=$((pauses + 1)); \
             [ $pauses -ne 30 ] || echo 'READY 3' >>/tmp/capture.log; }}"
        );
        let shown = in_the_guest(dir.path(), &stubs, &wait);
        let pauses = shown.lines().filter(|line| *line == "pause").count();
        (pauses, shown.replace("pause\n", ""))
    };
    let log = "SHOW 3 dark reader\nRESTART 3\n";
    assert_eq!(wait_with(log, true), (0, log.to_owned()));
    let log = "SHOW 3 dark reader\nREADY 33\n";
    assert_eq!(wait_with(log, true), (30, format!("{log}READY 3\n")));
    assert_eq!(wait_with(log, false), (20, log.to_owned()));
}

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

#[test]
fn a_black_screen_without_windows_is_a_failed_session() {
    let mut black = RgbImage::from_pixel(200, 150, image::Rgb([0, 0, 0]));
    for i in 0..20 {
        black.put_pixel(100 + i, 72, image::Rgb([255, 255, 255]));
    }
    assert!(session_is_black(&black));
    let desktop = RgbImage::from_pixel(200, 150, image::Rgb([44, 0, 30]));
    assert!(!session_is_black(&desktop));
}

#[test]
fn the_pointer_waits_in_the_last_pixel_of_the_screen_outside_a_centred_window() {
    assert_eq!(parked_pointer(1600, 1200), (1599, 1199));
    let (x, y) = parked_pointer(1600, 1200);
    assert!(x >= 160 + 1280 || y >= 200 + 800);
    assert_eq!(parked_pointer(0, 0), (0, 0));
}

#[test]
fn the_macos_start_passes_the_extra_variables() {
    let extra = ["READWYN_LIBRARY3D_ASSETS=/a/folder".to_owned()];
    let command = start_command("light library-3d-walk", "1-0", false, &extra);
    assert!(
        command.contains(
            " READWYN_LIBRARY3D_ASSETS=/a/folder /tmp/ryn-capture light library-3d-walk "
        ),
        "{command}"
    );
}
