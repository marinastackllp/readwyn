//! `blade-graphics` panics if the X server ends during a frame. Each case runs in a child, because a
//! panic hook belongs to a whole process.

use std::cell::Cell;
use std::process::{Command, Output};
use std::rc::Rc;

use gpui::{App, Application, draw_until_end_of_display};

const CASE: &str = "RYN_UI_END_OF_THE_X_SERVER";
const REPORT: &str = "a crash report";
const STORED: &str = "the quit stores";
const NO_FRAME: &str = "no later frame";

fn say(line: &str) {
    println!("\n{line}");
}

#[test]
fn app_in_a_child() {
    let Some(case) = std::env::var_os(CASE) else {
        return;
    };
    std::panic::set_hook(Box::new(|_| say(REPORT)));
    crate::report_no_end_of_display();
    let ends = case == "the server ends";
    Application::headless().run(move |cx: &mut App| {
        cx.on_app_quit(|_| {
            say(STORED);
            async {}
        })
        .detach();
        cx.spawn(async move |cx| {
            let ended = Rc::new(Cell::new(false));
            let has_ended: Rc<dyn Fn() -> bool> = Rc::new({
                let ended = ended.clone();
                move || ended.get()
            });
            let drawn = draw_until_end_of_display(has_ended.clone(), || {
                ended.set(ends);
                panic!("GPU error ERROR_SURFACE_LOST_KHR");
            });
            assert_eq!(drawn, None::<()>);
            if draw_until_end_of_display(has_ended, || ()).is_none() {
                say(NO_FRAME);
            }
            cx.update(|cx| cx.quit()).unwrap();
        })
        .detach();
    });
}

fn app(case: &str) -> (Output, String) {
    let end = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "end_of_the_x_server_tests::app_in_a_child"])
        .arg("--nocapture")
        .env(CASE, case)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&end.stdout).into_owned();
    (end, said)
}

#[test]
fn the_end_of_the_x_server_during_a_frame_quits_the_app_with_its_stores_and_no_report() {
    let (end, said) = app("the server ends");
    assert!(end.status.success(), "{said}");
    assert!(said.contains(STORED), "{said}");
    assert!(said.contains(NO_FRAME), "{said}");
    assert!(!said.contains(REPORT), "{said}");
}

#[test]
fn a_panic_of_a_frame_while_the_x_server_runs_stays_a_crash_with_its_report() {
    let (end, said) = app("the server runs");
    assert!(!end.status.success(), "{said}");
    assert!(said.contains(REPORT), "{said}");
    assert!(!said.contains(NO_FRAME), "{said}");
}
