use super::*;

fn parsed(args: &[&str]) -> Result<Options, String> {
    options(args.iter().map(|&arg| arg.to_owned()).collect())
}

#[test]
fn a_pid_that_is_no_process_id_is_an_error() {
    for bad in ["12x", "", "123\n456", "123\r", "0", "-5"] {
        let error = parsed(&["--pid", bad, "unnamed"]).unwrap_err();
        assert_eq!(error, format!("--pid needs a process ID, not {bad:?}"));
    }

    let good = parsed(&["--pid", "123", "press", "Read"]).unwrap();
    assert_eq!(good.pid, Some(123));
    assert_eq!(good.command, ["press", "Read"]);
}
