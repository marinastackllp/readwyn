use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[test]
fn the_command_ends_with_the_job_and_a_program_that_it_started_lives_on() {
    let mut command = Command::new("cmd.exe")
        .args(["/d", "/q"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let job = super::end_with_this_program(&command).unwrap();
    // The input stays open, so `cmd.exe` does not end by itself.
    let mut input = command.stdin.take().unwrap();
    input
        .write_all(b"start /b ping -n 6 127.0.0.1\r\n")
        .unwrap();
    let mut output = BufReader::new(command.stdout.take().unwrap());
    let mut line = Vec::new();
    while !String::from_utf8_lossy(&line).contains("127.0.0.1") {
        line.clear();
        assert_ne!(output.read_until(b'\n', &mut line).unwrap(), 0);
    }

    drop(job);
    let limit = Instant::now() + Duration::from_secs(30);
    while command.try_wait().unwrap().is_none() {
        assert!(Instant::now() < limit, "the command runs on");
        std::thread::sleep(Duration::from_millis(20));
    }
    // Each of the 6 answers and the summary name the address.
    let mut rest = Vec::new();
    output.read_to_end(&mut rest).unwrap();
    let named = String::from_utf8_lossy(&rest).matches("127.0.0.1").count();
    assert!(named >= 7, "the started program ended early: {named}");
}
