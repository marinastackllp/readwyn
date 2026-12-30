//! The app runs in a child, because its end belongs to a whole process.

use std::process::Command;

use gpui::{App, Application};

const CHILD: &str = "RYN_UI_END_AFTER_THE_STORES";
const STORED: &str = "the quit stores";
const ENDED: &str = "the app ends";

fn end(status: i32) -> ! {
    println!("\n{ENDED}");
    std::process::exit(status)
}

#[test]
fn app_in_a_child() {
    if std::env::var_os(CHILD).is_none() {
        return;
    }
    Application::headless().run(|cx: &mut App| {
        cx.on_app_quit(|cx| {
            // It runs as late as the stores of a window that closes.
            cx.defer(|_| println!("\n{STORED}"));
            async {}
        })
        .detach();
        crate::end_after_the_stores(end, cx);
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
    panic!("the quit did not end the process");
}

#[test]
fn a_quit_ends_the_process_after_its_stores() {
    let test = "end_after_the_stores_tests::app_in_a_child";
    let child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture"])
        .env(CHILD, "1")
        .output()
        .unwrap();
    assert_eq!(child.status.code(), Some(0), "{child:?}");
    let said = String::from_utf8_lossy(&child.stdout);
    let lines = said.lines().filter(|line| [STORED, ENDED].contains(line));
    assert_eq!(lines.collect::<Vec<_>>(), [STORED, ENDED]);
}
