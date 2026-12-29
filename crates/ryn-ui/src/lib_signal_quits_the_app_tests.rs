//! Each case runs the event loop of Linux in a child, because a signal goes to a whole process.

use std::io::{BufRead, BufReader};
use std::os::unix::process::ExitStatusExt;
use std::process::{Child, Command, Stdio};

use gpui::{App, Application};

const CASE: &str = "RYN_UI_SIGNALLED_APP";
const READY: &str = "the app runs";
const ASKED: &str = "the app is asked, time";
const STORED: &str = "the quit stores";

fn say(line: &str) {
    println!("\n{line}");
}

#[test]
fn app_in_a_child() {
    let Some(case) = std::env::var_os(CASE) else {
        return;
    };
    Application::headless().run(move |cx: &mut App| {
        crate::install(cx);
        if case == "refuses once" {
            let mut asked = 0;
            cx.on_should_quit(move |_| {
                asked += 1;
                say(&format!("{ASKED} {asked}"));
                asked > 1
            });
        }
        cx.on_app_quit(|_| {
            say(STORED);
            async {}
        })
        .detach();
        cx.spawn(async |_| say(READY)).detach();
    });
}

struct Signalled {
    child: Child,
    lines: std::io::Lines<BufReader<std::process::ChildStdout>>,
}

impl Signalled {
    fn start(case: &str) -> Self {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "signal_quits_the_app_tests::app_in_a_child"])
            .arg("--nocapture")
            .env(CASE, case)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let lines = BufReader::new(child.stdout.take().unwrap()).lines();
        let mut app = Self { child, lines };
        assert!(app.says(READY), "the app did not start");
        app
    }

    /// `false`: the process ended without the line.
    fn says(&mut self, wanted: &str) -> bool {
        self.lines.any(|line| line.unwrap() == wanted)
    }

    fn send(&self, signal: libc::c_int) {
        // SAFETY: the child is not reaped yet, so the PID is its own.
        let sent = unsafe { libc::kill(self.child.id() as libc::pid_t, signal) };
        assert_eq!(sent, 0);
    }

    fn ends_after_its_stores(mut self) {
        let stored = self.says(STORED);
        let status = self.child.wait().unwrap();
        assert_eq!(status.signal(), None, "the signal ended the app");
        assert!(stored, "the app ended without the stores of its quit");
        assert!(status.success(), "{status}");
    }
}

#[test]
fn a_signal_of_the_end_of_the_session_quits_the_app_with_its_stores() {
    for signals in [
        &[libc::SIGTERM][..],
        &[libc::SIGHUP],
        // The scope of a login gets both.
        &[libc::SIGTERM, libc::SIGHUP],
    ] {
        let app = Signalled::start("quits");
        for signal in signals {
            app.send(*signal);
        }
        app.ends_after_its_stores();
    }
}

#[test]
fn an_app_that_refuses_the_quit_runs_on_and_the_next_signal_asks_again() {
    let mut app = Signalled::start("refuses once");
    app.send(libc::SIGTERM);
    assert!(app.says(&format!("{ASKED} 1")), "the signal did not ask");
    app.send(libc::SIGTERM);
    assert!(app.says(&format!("{ASKED} 2")), "the app did not run on");
    app.ends_after_its_stores();
}
