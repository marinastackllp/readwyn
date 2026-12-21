use super::*;

#[test]
fn a_stop_ends_the_group_of_each_timeout_child_and_no_other_child() {
    let dir = tempfile::tempdir().expect("temp");
    let other = dir.path().join("other");
    let grandchild = dir.path().join("grandchild");
    // A parent with two children `timeout` (the second with a child of its own, as `cargo`
    // under `timeout`) and one other child that must end on its own.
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
    // The child `timeout` starts 300 ms after the stop begins, as a command whose thread
    // read `signalled()` just before the signal.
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
