// Regression of the fuzz target `pdb_dump` (`docs/fuzzing.md`, "Fuzzing"): the input
// `pdb_dump-timeout-1bb4d302c5b8` is an AZW3 book of `corpus/` with changed bytes. Its
// guide index gives a count of 4,294,905,052 CNCX records at offset 52 of the INDX header
// record. The index reader tried each record of that count, so one dump took more than
// 10 s. The reader must stop at the end of the book (`docs/security.md`).

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

/// The fuzz input, a private file (`ryn_test_rules::private`).
const FIXTURE: &str = "crates/ryn-convert/tests/fixtures/fuzz/pdb_dump-timeout-1bb4d302c5b8";

#[test]
fn fuzz_crash_pdb_dump_of_a_huge_cncx_count_ends_in_time() {
    let Some(fixture) = ryn_test_rules::private::file(FIXTURE) else {
        return;
    };
    let data = std::fs::read(fixture).expect("the fuzz fixture of pdb_dump");
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(ryn_convert::dump(&data));
    });
    match receiver.recv_timeout(Duration::from_secs(10)) {
        Ok(dump) => assert!(
            dump.contains("-- guide index"),
            "the dump reports the guide index, which has the huge CNCX count:\n{dump}"
        ),
        Err(mpsc::RecvTimeoutError::Timeout) => {
            panic!("the dump of the fuzz input did not end in 10 s")
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            panic!("the dump thread ended without a result (a panic)")
        }
    }
}
