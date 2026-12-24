use super::*;

const RED: &str = "\u{1b}[1m\u{1b}[38;5;255m\u{1b}[48;5;240m readwyn \u{1b}[0m\u{1b}[1m\u{1b}[38;5;235m\u{1b}[48;5;204m check \u{1b}[0m\u{1b}[1m\u{1b}[38;5;235m\u{1b}[48;5;9m  1 error  \u{1b}[0m";
const GREEN: &str = "\u{1b}[1m\u{1b}[38;5;255m\u{1b}[48;5;240m readwyn \u{1b}[0m\u{1b}[1m\u{1b}[38;5;235m\u{1b}[48;5;204m check \u{1b}[0m";

#[test]
fn the_colors_of_the_terminal_go() {
    assert_eq!(plain(GREEN), " readwyn  check ");
    assert_eq!(
        plain("\u{1b}[1m\u{1b}[92m    Checking\u{1b}[0m x"),
        "    Checking x"
    );
}

#[test]
fn the_status_line_of_bacon_ends_a_run() {
    assert_eq!(run_end(&plain(GREEN)), Some(RunEnd { failed: false }));
    assert_eq!(run_end(&plain(RED)), Some(RunEnd { failed: true }));
    assert_eq!(
        run_end(" readwyn  check   2 warnings  "),
        Some(RunEnd { failed: false })
    );
    assert_eq!(
        run_end(" tmp  check  Command error code: 101 "),
        Some(RunEnd { failed: true })
    );
    assert_eq!(run_end("    Checking ryn-core v0.1.0"), None);
    assert_eq!(run_end("error[E0308]: mismatched types"), None);
    assert_eq!(run_end("  |     check the value"), None);
}

#[test]
fn the_last_whole_run_is_the_result() {
    let log = format!(
        "    Checking a\n{GREEN}\n    Checking a\nerror[E0308]: mismatched types\n{RED}\n    Checking a\n"
    );
    let (text, end) = last_run(&log).unwrap();
    assert!(end.failed);
    assert_eq!(
        text,
        "    Checking a\nerror[E0308]: mismatched types\n readwyn  check   1 error  "
    );
    assert!(last_run("    Checking a\n").is_none());
}

#[test]
fn the_watcher_runs_bacon_headless_in_the_tree_with_the_arguments_of_check() {
    let script = start_script(&["-p".to_owned(), "ryn-core".to_owned()]);
    assert!(script.contains(&format!("cd {}", crate::TREE)), "{script}");
    assert!(
        script.contains("bacon --headless --job check -- -p ryn-core"),
        "{script}"
    );
    assert!(script.contains(LOG) && script.contains(PID), "{script}");
    assert!(script.find(&stop_script()).is_some(), "{script}");
}

#[test]
fn watch_and_check_take_a_work_container() {
    use crate::{WORK_POOL, pools};
    let args = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(pools(&args(&["watch", "-p", "ryn-core"])), [WORK_POOL]);
    assert_eq!(pools(&args(&["watch", "stop"])), [WORK_POOL]);
    assert_eq!(pools(&args(&["check"])), [WORK_POOL]);
}

fn result_of(looks: &[(bool, &str)]) -> (String, RunEnd) {
    let mut looks = looks.iter();
    newest_run(Duration::ZERO, || {
        let (busy, text) = looks.next().expect("a look after the result");
        Ok(Some(Look {
            busy: *busy,
            text: (*text).to_owned(),
        }))
    })
    .unwrap()
    .unwrap()
}

#[test]
fn the_end_of_an_older_run_is_not_the_result_of_a_check() {
    let old = format!("{GREEN}\n");
    let started = format!("{GREEN}\n    Checking a\n");
    let ended = format!("{GREEN}\n    Checking a\n{RED}\n");
    let red = (
        "    Checking a\n readwyn  check   1 error  ".to_owned(),
        RunEnd { failed: true },
    );
    assert_eq!(
        result_of(&[(false, &started), (false, &ended), (false, &ended)]),
        red,
        "the new run ended after the look at the log"
    );
    assert_eq!(
        result_of(&[
            (false, &old),
            (true, &old),
            (false, &ended),
            (false, &ended)
        ]),
        red,
        "the new run started after the look at cargo"
    );
}

#[test]
fn a_look_that_lost_its_end_says_nothing() {
    let look = |busy, text: &str| {
        Some(Look {
            busy,
            text: text.to_owned(),
        })
    };
    assert_eq!(look_of("a\nb\n\nidle\n"), look(false, "a\nb\n"));
    assert_eq!(look_of("a\n\nbusy\n"), look(true, "a\n"));
    assert_eq!(look_of("\nidle\n"), look(false, ""));
    for cut in ["", "\n", "a\nb\n", "a\nb\n\nid", "idle\n"] {
        assert_eq!(look_of(cut), None, "{cut:?}");
    }
}
