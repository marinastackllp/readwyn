use super::*;

#[test]
fn the_status_of_a_closed_pool_gives_its_line_and_an_open_pool_none() {
    // The form of `closedLine` of `dc-lease` (`src/close.ts` of the lease tool).
    let closed = "readwyn-macos:\n  closed since 2026-12-19 08:00:00 UTC (3 min) by \
                  user@machine, with --now: the owner needs the Mac\n  readwyn-vm  free\n";
    assert_eq!(
        closed_in_status(closed).as_deref(),
        Some(
            "closed since 2026-12-19 08:00:00 UTC (3 min) by user@machine, with --now: the owner \
             needs the Mac"
        )
    );
    let open = "readwyn-macos:\n  readwyn-vm  landing  held 1 min, idle 38 s\n  waiting: \
                sid-1 (ticket 221, 1197 s)\n";
    assert_eq!(closed_in_status(open), None);
    assert_eq!(closed_in_status(""), None);
}

#[test]
fn the_notes_of_the_owner_name_the_pool() {
    assert_eq!(owner_closed("readwyn-macos"), OWNER_CLOSED);
    assert_eq!(
        owner_closed("readwyn-linux"),
        "the owner closed the pool readwyn-linux"
    );
    // The note stands in parentheses in the record of a landing.
    assert!(!OWNER_CLOSED.contains(['(', ')']));
}

/// A stand-in `dc-lease` whose `status` prints `output` and ends with `status`; each call
/// appends its verb to `calls`.
#[cfg(unix)]
fn stand_in(dir: &std::path::Path, output: &str, status: i32) -> String {
    let program = dir.join("dc-lease");
    ryn_test_rules::script::write(
        &program,
        &format!(
            "#!/bin/sh\necho \"$1 $2\" >> {calls}\nprintf '%s' '{output}'\nexit {status}\n",
            calls = dir.join("calls").display()
        ),
    );
    program.display().to_string()
}

#[cfg(unix)]
const CLOSED_STATUS: &str = "readwyn-linux:\n  closed since 2026-12-19 08:00:00 UTC (3 min) by \
                             user@machine, with --now: the owner needs the server\n";

#[cfg(unix)]
#[test]
fn a_69_is_a_close_only_if_the_status_does_not_show_the_pool_open() {
    let dir = tempfile::tempdir().unwrap();
    let closed_pool = stand_in(dir.path(), CLOSED_STATUS, 0);
    assert!(closed_after(Some(69), &closed_pool, "readwyn-linux"));
    // Only a 69 asks the status.
    assert!(!closed_after(Some(1), &closed_pool, "readwyn-linux"));
    assert!(!closed_after(None, &closed_pool, "readwyn-linux"));
    let calls = std::fs::read_to_string(dir.path().join("calls")).unwrap();
    assert_eq!(calls, "status readwyn-linux\n");

    // A command under `dc-lease run` that ends with 69 itself: the pool is open.
    let open = tempfile::tempdir().unwrap();
    let open_pool = stand_in(open.path(), "readwyn-linux:\n  box-1  free\n", 0);
    assert!(!closed_after(Some(69), &open_pool, "readwyn-linux"));

    // A status call that fails keeps the close: the tool claims no more.
    let broken = tempfile::tempdir().unwrap();
    let failed = stand_in(broken.path(), "", 1);
    assert!(closed_after(Some(69), &failed, "readwyn-linux"));
    assert!(status_line(&failed, "readwyn-linux").is_err());
    let missing = broken.path().join("no-such-program").display().to_string();
    assert!(closed_after(Some(69), &missing, "readwyn-linux"));
}
