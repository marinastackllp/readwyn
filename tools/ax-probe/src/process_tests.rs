use super::*;

fn parsed(args: &[&str]) -> Result<Options, String> {
    options(args.iter().map(|&arg| arg.to_owned()).collect())
}

#[test]
fn a_pid_that_is_no_process_id_is_an_error() {
    for bad in ["12x", "", "123\n456", "123\r", "0", "-5"] {
        let error = parsed(&["--pid", bad, "unnamed"]).unwrap_err();
        assert_eq!(error, format!("--pid needs a process ID, not {bad:?}"));
    }

    let good = parsed(&["--pid", "123", "press", "Read"]).unwrap();
    assert_eq!(good.pid, Some(123));
    assert_eq!(good.command, ["press", "Read"]);
}

#[test]
fn the_app_is_chosen_and_not_a_newer_process_without_a_window() {
    let app = "  100    02:05 /Applications/Readwyn.app/Contents/MacOS/readwyn\n";
    for windowless in ["--server", "--cli books", "--cli-host"] {
        let newer = format!("  200    00:03 readwyn {windowless}\n");
        assert_eq!(newest_app(&format!("{app}{newer}")), Some(100));
        assert_eq!(newest_app(&newer), None);
    }
}

#[test]
fn of_two_apps_the_newer_one_is_chosen() {
    let ps = "  7 1-00:00:01 readwyn\n 12 23:59:59 readwyn a.epub\n 90 1-00:00:00 readwyn\n";
    assert_eq!(newest_app(ps), Some(12));
    assert_eq!(
        newest_app(" 41 00:01 readwyn\n 42 00:01 readwyn\n"),
        Some(42)
    );
    assert_eq!(newest_app(""), None);
}
