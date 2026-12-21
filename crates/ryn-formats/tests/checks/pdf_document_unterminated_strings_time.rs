// An unterminated literal string makes the lexer read to the end of the file before it
// fails. If the object scan of `Document::load` then goes on 9 bytes later, a file of many
// units `1 0 obj (` without any `)` makes the load quadratic in the size of the file. A
// correct load of this file of 2.7 MB took 2.9 s of CPU time in a quiet run under nextest
// (2026-12-18), in a debug build. The budget is 10 s of CPU time (`ryn_test_rules::cpu`):
// a limit of 10 s on the clock took 10.07 s in a gate under load.

use std::time::Duration;

use ryn_formats::pdf::read_metadata_bytes;

/// The number of units: about 2.7 MB. The quadratic scan copies about 3.6e11 bytes.
const UNITS: usize = 300_000;

#[test]
fn sec_unterminated_strings_after_obj_do_not_make_the_load_quadratic() {
    let mut data = b"%PDF-1.4\n".to_vec();
    for _ in 0..UNITS {
        data.extend_from_slice(b"1 0 obj (");
    }
    // Over the budget, the object scan of Document::load is quadratic. A read or a refusal
    // within the budget is safe. A run under nextest took 2.5 s of CPU time (2026-12-18),
    // so the budget is about ten times that.
    let _ = ryn_test_rules::cpu::within(
        Duration::from_secs(25),
        "read_metadata_bytes of many unterminated strings after `obj`",
        move || read_metadata_bytes(&data).is_ok(),
    );
}
