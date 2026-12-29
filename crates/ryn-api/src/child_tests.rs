#![cfg(unix)]

use std::process::Command;
use std::time::{Duration, Instant};

use super::*;

#[test]
fn a_program_that_does_not_end_is_killed_at_its_deadline() {
    use std::os::fd::AsRawFd as _;
    use std::os::unix::process::CommandExt as _;
    let start = Instant::now();
    let (mut pipe, held) = io::pipe().unwrap();
    let fd = held.as_raw_fd();
    let mut command = Command::new("sleep");
    command.arg("30");
    // SAFETY: `fcntl` is safe between a fork and an exec, and `held` lives until after the start.
    unsafe {
        command.pre_exec(move || match libc::fcntl(fd, libc::F_SETFD, 0) {
            -1 => Err(io::Error::last_os_error()),
            _ => Ok(()),
        });
    }
    let deadline = Duration::from_millis(50);
    let result = run(&mut command, None, deadline);
    assert!(
        matches!(result, Err(ChildError::TimedOut(d)) if d == deadline),
        "{result:?}"
    );
    drop(held);
    // The pipe ends with the program.
    pipe.read_to_end(&mut Vec::new()).unwrap();
    assert!(
        start.elapsed() < Duration::from_secs(20),
        "the program still runs after its deadline"
    );
}

#[test]
fn a_large_input_comes_back_whole() {
    let input: Vec<u8> = (0..1 << 20).map(|i| b'a' + (i % 26) as u8).collect();
    let finished = run(
        &mut Command::new("cat"),
        Some(&input),
        Duration::from_secs(30),
    )
    .unwrap();
    assert!(finished.status.success());
    assert_eq!(finished.stdout.len(), input.len());
    assert!(finished.stdout == input);
    assert!(finished.stderr.is_empty());
}

#[test]
fn a_failed_program_gives_its_status_and_its_error_output() {
    let finished = run(
        Command::new("sh").args(["-c", "echo no >&2; exit 3"]),
        None,
        Duration::from_secs(30),
    )
    .unwrap();
    assert!(!finished.status.success());
    assert_eq!(finished.status.code(), Some(3));
    assert_eq!(finished.stderr, b"no\n");
    assert!(finished.stdout.is_empty());
}

#[test]
fn a_program_that_does_not_exist_does_not_start() {
    let result = run(
        &mut Command::new("/nonexistent/readwyn-no-such-program"),
        Some(b"text"),
        Duration::from_secs(5),
    );
    assert!(
        matches!(result, Err(ChildError::NotStarted(_))),
        "{result:?}"
    );
}

#[test]
fn a_program_that_does_not_read_its_input_still_finishes() {
    let input = vec![b'x'; 1 << 20];
    let finished = run(
        Command::new("sh").args(["-c", "echo done"]),
        Some(&input),
        Duration::from_secs(30),
    )
    .unwrap();
    assert!(finished.status.success());
    assert_eq!(finished.stdout, b"done\n");
}

#[test]
fn a_grandchild_that_keeps_the_output_open_does_not_block_past_the_deadline() {
    let start = Instant::now();
    let result = run(
        Command::new("sh").args(["-c", "sleep 5 & echo started"]),
        None,
        Duration::from_millis(200),
    );
    assert!(matches!(result, Err(ChildError::TimedOut(_))), "{result:?}");
    assert!(
        start.elapsed() < Duration::from_secs(4),
        "{:?}",
        start.elapsed()
    );
}
