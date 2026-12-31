use std::io::Read;

use super::*;

const WAIT: Duration = Duration::from_millis(20);

#[test]
fn a_status_that_is_slower_than_all_waits_does_not_end_the_waits_before_the_last_one() {
    let log = tempfile::tempfile().unwrap();
    let start = Instant::now();
    let mut named = Vec::new();
    let ended = run_in_waits(
        Command::new("sleep").arg("30"),
        &log,
        WAIT,
        10,
        &AtomicBool::new(false),
        None,
        &mut |n| {
            named.push(n);
            if n == 2 {
                std::thread::sleep((WAIT * 20).saturating_sub(start.elapsed()));
            }
        },
    );
    assert_eq!(ended, (End::TimedOut, 10));
    assert_eq!(named, (1..=10).collect::<Vec<_>>());
}

#[test]
fn a_command_that_ends_before_the_border_of_a_wait_ends_in_that_wait() {
    let mut child = Command::new("sh")
        .args(["-c", "read -r _; exit 0"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let (mut input, mut output) = (child.stdin.take(), child.stdout.take().unwrap());
    let mut ticks = 0;
    let end = wait_ticking(
        child,
        Duration::from_secs(60),
        &AtomicBool::new(false),
        false,
        &mut |_| ticks += 1,
        &mut || {
            drop(input.take());
            output.read_to_end(&mut Vec::new()).unwrap();
            std::thread::sleep(WAIT * 5);
        },
    );
    assert_eq!(end, End::Exit(Some(0)));
    assert_eq!(ticks, 1);
}
