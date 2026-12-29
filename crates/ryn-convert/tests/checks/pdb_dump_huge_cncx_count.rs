use std::time::Duration;

const FIXTURE: &str = "crates/ryn-convert/tests/fixtures/fuzz/pdb_dump-timeout-1bb4d302c5b8";

#[test]
fn fuzz_crash_pdb_dump_of_a_huge_cncx_count_ends_in_time() {
    let Some(fixture) = ryn_test_rules::private::file(FIXTURE) else {
        return;
    };
    let data = std::fs::read(fixture).expect("the fuzz fixture of pdb_dump");
    let dump = ryn_test_rules::cpu::within(
        Duration::from_secs(1),
        "the dump of an index with a huge CNCX count",
        move || ryn_convert::dump(&data),
    );
    assert!(
        dump.contains("-- guide index"),
        "the dump reports the guide index, which has the huge CNCX count:\n{dump}"
    );
}
