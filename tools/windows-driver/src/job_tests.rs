use super::*;

#[test]
fn a_job_writes_its_output_and_then_its_status() {
    let runner = runner_cmd("ryn-job-7");
    assert!(runner.contains(r"-File C:\work\jobs\ryn-job-7.ps1 > C:\work\jobs\ryn-job-7.log 2>&1"));
    assert!(runner.ends_with("echo %errorlevel% > C:\\work\\jobs\\ryn-job-7.done\r\n"));
}

#[test]
fn a_job_starts_as_a_task_of_system() {
    let start = start_script("ryn-job-7");
    assert!(start.contains("-UserId SYSTEM"));
    assert!(start.contains(r#"-Execute "C:\work\jobs\ryn-job-7.cmd""#));
    assert!(start.contains("Start-ScheduledTask -TaskName ryn-job-7"));
}

#[test]
fn a_new_job_stops_only_the_jobs_of_its_own_command() {
    let task = |command: &str| {
        let script = stop_script(command);
        let (_, rest) = script.split_once("-TaskName \"").unwrap();
        rest.split_once("*\"").unwrap().0.to_owned()
    };
    for command in ["test", "package"] {
        assert!(job_id(command).starts_with(&task(command)));
    }
    assert!(!job_id("package").starts_with(&task("test")));
    assert!(stop_script("test").contains(r"C:\work\jobs\ryn-job-test-*"));
}

#[test]
fn the_status_of_a_job_is_its_number() {
    assert_eq!(parse_status("0 \r\n"), Some(0));
    assert_eq!(parse_status("\u{feff}101\r\n"), Some(101));
    assert_eq!(parse_status(""), None);
}

#[test]
fn a_start_that_lost_its_answer_but_runs_is_not_started_again() {
    let tries = std::cell::Cell::new(0);
    let start = || {
        tries.set(tries.get() + 1);
        Err("EOF".to_string())
    };
    assert_eq!(start_with_retries(start, || true, Duration::ZERO), Ok(()));
    assert_eq!(tries.get(), 1);
}

#[test]
fn a_start_that_failed_is_tried_three_times() {
    let tries = std::cell::Cell::new(0);
    let start = || {
        tries.set(tries.get() + 1);
        Ok(1)
    };
    assert!(start_with_retries(start, || false, Duration::ZERO).is_err());
    assert_eq!(tries.get(), 3);
}

#[test]
fn a_resumable_job_restarts_the_vm_after_a_silence_of_the_agent_a_few_times_only() {
    let short = SILENCE - Duration::from_secs(1);
    assert_eq!(on_silence(short, 0, true), Silence::Wait);
    assert_eq!(on_silence(SILENCE, 0, true), Silence::Restart);
    assert_eq!(on_silence(SILENCE, RESTARTS - 1, true), Silence::Restart);
    assert_eq!(on_silence(SILENCE, RESTARTS, true), Silence::GiveUp);
    assert_eq!(on_silence(short, 0, false), Silence::Wait);
    assert_eq!(on_silence(SILENCE, 0, false), Silence::GiveUp);
}
