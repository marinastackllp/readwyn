//! The app runs in a child, because an exit handler belongs to a whole process.

use std::process::Command;

use gpui::{App, Application};

const CHILD: &str = "RYN_UI_END_WITHOUT_EXIT_HANDLERS";
const STORED: &str = "the quit stores";

extern "C" fn crash() {
    std::process::abort();
}

#[test]
fn app_in_a_child() {
    if std::env::var_os(CHILD).is_none() {
        return;
    }
    Application::headless().run(|cx: &mut App| {
        cx.on_app_quit(|cx| {
            // It runs as late as the stores of a window that closes.
            cx.defer(|_| {
                println!("\n{STORED}");
                // SAFETY: `crash` takes no argument and does not unwind.
                assert_eq!(unsafe { libc::atexit(crash) }, 0);
            });
            async {}
        })
        .detach();
        crate::end_without_exit_handlers(cx);
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

#[test]
fn a_quit_runs_no_exit_handler_of_a_library() {
    let test = "end_without_exit_handlers_tests::app_in_a_child";
    let end = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture"])
        .env(CHILD, "1")
        .output()
        .unwrap();
    assert_eq!(end.status.code(), Some(0), "{end:?}");
    let said = String::from_utf8_lossy(&end.stdout);
    assert!(said.lines().any(|line| line == STORED), "{said}");
}
