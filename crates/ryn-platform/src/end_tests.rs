use std::process::Command;

const CHILD: &str = "RYN_PLATFORM_END_CHILD";

extern "C" fn crash() {
    std::process::abort();
}

#[test]
fn the_end_writes_the_output_and_runs_no_exit_handler() {
    if std::env::var_os(CHILD).is_some() {
        // SAFETY: `crash` takes no argument and does not unwind.
        assert_eq!(unsafe { libc::atexit(crash) }, 0);
        print!("no end of the line");
        super::end(7);
    }
    let test = "end::tests::the_end_writes_the_output_and_runs_no_exit_handler";
    let end = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture"])
        .env(CHILD, "1")
        .output()
        .unwrap();
    assert_eq!(end.status.code(), Some(7), "{end:?}");
    let said = String::from_utf8_lossy(&end.stdout);
    assert!(said.ends_with("no end of the line"), "{said}");
}
