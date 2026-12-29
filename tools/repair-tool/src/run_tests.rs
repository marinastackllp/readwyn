use super::*;

const PATIENCE: Duration = Duration::from_secs(60);

fn wait_until(what: &str, mut ready: impl FnMut() -> bool) {
    let deadline = Instant::now() + PATIENCE;
    while !ready() {
        assert!(Instant::now() < deadline, "no end of the wait: {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A process that ended and that no parent has waited for yet is a zombie, and does not run.
fn runs(pid: &str) -> bool {
    let out = Command::new("ps")
        .args(["-o", "stat=", "-p", pid.trim()])
        .output()
        .expect("ps");
    let stat = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    !stat.is_empty() && !stat.starts_with('Z')
}

#[test]
fn a_stop_ends_the_group_of_each_timeout_child_and_no_other_child() {
    let dir = tempfile::tempdir().expect("temp");
    let mut parent = Command::new("sh")
        .args([
            "-c",
            "timeout 60 sh -c 'echo $$ > one.new; mv one.new one; exec sleep 60' & \
             timeout 60 sh -c 'sleep 60 & echo $! > two.new; mv two.new two; wait' & \
             sleep 60 & echo $! > other.new; mv other.new other; wait",
        ])
        .current_dir(dir.path())
        .spawn()
        .expect("sh");
    let names = ["one", "two", "other"].map(|name| dir.path().join(name));
    wait_until("the three children run", || {
        names.iter().all(|n| n.exists())
    });
    let [one, grandchild, other] =
        names.map(|name| std::fs::read_to_string(name).expect("the process id"));

    let stopped = stop_children_of(parent.id());

    assert_eq!(stopped.len(), 2, "{stopped:?}");
    wait_until("the timeout children end", || {
        !runs(&one) && !runs(&grandchild)
    });
    assert!(runs(&other), "the other child ended too");
    let other = other.trim().parse::<i32>().expect("the process id");
    // SAFETY: kill(2) of a child of `parent`, which waits for it.
    assert_eq!(unsafe { libc::kill(other, libc::SIGTERM) }, 0);
    parent.wait().expect("wait");
}

#[test]
fn a_stop_also_ends_a_command_that_starts_just_after_the_signal() {
    let dir = tempfile::tempdir().expect("temp");
    let (go, started) = (dir.path().join("go"), dir.path().join("started"));
    let mut parent = Command::new("sh")
        .args([
            "-c",
            "while [ ! -e go ]; do sleep 0.01; done; \
             timeout 60 sh -c 'touch started; exec sleep 60' & wait",
        ])
        .current_dir(dir.path())
        .spawn()
        .expect("sh");
    let mut start_late = || {
        std::fs::write(&go, "").expect("go");
        wait_until("the late command starts", || started.exists());
    };
    let stopped = stop_children_settled_of(parent.id(), &mut start_late);
    assert_eq!(stopped.len(), 1, "{stopped:?}");
    parent.wait().expect("wait");
}

#[test]
fn a_followed_command_shows_its_output_while_it_runs_and_keeps_it_after_its_limit() {
    let dir = tempfile::tempdir().expect("temp");
    let log = dir.path().join("x.log");
    std::fs::write(&log, "the run before\n").expect("log");
    let mut seen = Vec::new();
    // 124 is the status of `timeout` after its limit.
    let script = "until_seen() { while [ ! -e \"seen-$1\" ]; do sleep 0.01; done; }\n\
                  echo one; until_seen 1; echo two >&2; until_seen 2; exit 124";
    let words = ["sh", "-c", script];
    let ended = follow(dir.path(), dir.path(), "x", &words, PATIENCE, &mut |text| {
        seen.push(text.to_owned());
        std::fs::write(dir.path().join(format!("seen-{}", seen.len())), "").expect("seen");
    });
    assert!(ended.timed_out, "{ended:?}");
    assert_eq!(ended.text, "one\ntwo\n");
    assert_eq!(seen, ["one\n", "one\ntwo\n"]);
    assert_eq!(std::fs::read_to_string(&log).expect("log"), "one\ntwo\n");
}

#[test]
fn a_command_with_a_limit_under_a_second_ends() {
    let words = ["sleep", "100"];
    type Start = fn(&Path, &[&str]) -> Ended;
    let forms: [(&str, Start); 3] = [
        ("run", |dir, words| {
            run(dir, dir, "run", words, Duration::ZERO)
        }),
        ("script", |dir, words| {
            let limit = Duration::from_millis(900);
            script(dir, dir, "script", &words.join(" "), &[], limit)
        }),
        ("follow", |dir, words| {
            follow(dir, dir, "follow", words, Duration::ZERO, &mut |_| {})
        }),
    ];
    std::thread::scope(|scope| {
        for (form, start) in forms {
            scope.spawn(move || {
                let dir = tempfile::tempdir().expect("temp");
                let ended = start(dir.path(), &words);
                // Without a limit of `timeout`, the command ends 60 s later, with no status.
                assert_eq!(ended.status, Some(124), "{form}: {ended:?}");
                assert!(ended.timed_out, "{form}: {ended:?}");
                assert!(!ended.completed(), "{form}: {ended:?}");
                let why = ended.why_not_run(Duration::from_secs(180));
                assert_eq!(why, "it passed its time limit of 3 min", "{form}");
            });
        }
    });
}
