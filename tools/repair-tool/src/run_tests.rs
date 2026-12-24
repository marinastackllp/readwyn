use super::*;

#[test]
fn a_stop_ends_the_group_of_each_timeout_child_and_no_other_child() {
    let dir = tempfile::tempdir().expect("temp");
    let other = dir.path().join("other");
    let grandchild = dir.path().join("grandchild");
    let script = format!(
        "timeout 60 sleep 60 & timeout 60 sh -c '(sleep 3; touch {g}) & sleep 60' & \
         (sleep 2; touch {o}) & wait",
        g = grandchild.display(),
        o = other.display()
    );
    let start = Instant::now();
    let mut parent = Command::new("sh")
        .args(["-c", &script])
        .spawn()
        .expect("sh");
    std::thread::sleep(Duration::from_millis(500));
    let stopped = stop_children_of(parent.id());
    assert_eq!(stopped.len(), 2, "{stopped:?}");
    parent.wait().expect("wait");
    assert!(
        start.elapsed() < Duration::from_secs(10),
        "{:?}",
        start.elapsed()
    );
    std::thread::sleep(Duration::from_secs(3));
    assert!(other.exists(), "the other child ran to its end");
    assert!(
        !grandchild.exists(),
        "the child of the timeout child ended too"
    );
}

#[test]
fn a_stop_also_ends_a_command_that_starts_just_after_the_signal() {
    let start = Instant::now();
    let mut parent = Command::new("sh")
        .args(["-c", "sleep 0.3; timeout 60 sleep 60 & wait"])
        .spawn()
        .expect("sh");
    std::thread::sleep(Duration::from_millis(50));
    let stopped = stop_children_settled_of(parent.id());
    parent.wait().expect("wait");
    assert_eq!(stopped.len(), 1, "{stopped:?}");
    assert!(
        start.elapsed() < Duration::from_secs(10),
        "{:?}",
        start.elapsed()
    );
}

#[test]
fn a_followed_command_shows_its_output_while_it_runs_and_keeps_it_after_its_limit() {
    let dir = tempfile::tempdir().expect("temp");
    let log = dir.path().join("x.log");
    std::fs::write(&log, "the run before\n").expect("log");
    let mut seen = Vec::new();
    let words = ["sh", "-c", "echo one; sleep 1; echo two >&2; exec sleep 60"];
    let limit = Duration::from_secs(3);
    let ended = follow(dir.path(), dir.path(), "x", &words, limit, &mut |text| {
        seen.push(text.to_owned());
    });
    assert!(ended.timed_out, "{ended:?}");
    assert_eq!(ended.text, "one\ntwo\n");
    assert_eq!(seen, ["one\n", "one\ntwo\n"]);
    assert_eq!(std::fs::read_to_string(&log).expect("log"), "one\ntwo\n");
}

fn assert_ends_at_its_limit(run: impl FnOnce(&Path) -> Ended) {
    let dir = tempfile::tempdir().expect("temp");
    let start = Instant::now();
    let ended = run(dir.path());
    assert!(ended.timed_out, "{ended:?}");
    assert!(start.elapsed() < Duration::from_secs(30), "{ended:?}");
}

#[test]
fn a_command_with_a_limit_of_0_ends() {
    assert_ends_at_its_limit(|dir| run(dir, dir, "run", &["sleep", "100"], Duration::ZERO));
}

#[test]
fn a_script_with_a_limit_under_a_second_ends() {
    let limit = Duration::from_millis(900);
    assert_ends_at_its_limit(|dir| script(dir, dir, "script", "sleep 100", &[], limit));
}

#[test]
fn a_followed_command_with_a_limit_of_0_ends() {
    let words = ["sleep", "100"];
    assert_ends_at_its_limit(|dir| follow(dir, dir, "follow", &words, Duration::ZERO, &mut |_| {}));
}
