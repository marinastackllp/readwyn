use super::note;

#[test]
fn a_step_of_tests_gives_its_compile_its_links_its_run_and_the_load() {
    let log = "\
load of the server: 12.52 9.91 8.39 3/1844 1472466
   Compiling ryn-app v0.1.0 (/work/readwyn/crates/ryn-app)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 4m 17s
links: 512 s
     Summary [ 122.645s] 16041 tests run: 16041 passed (2 slow), 107 skipped
";
    assert_eq!(
        note(log).as_deref(),
        Some("compile 257 s, links 512 s, 16041 tests 123 s, load 12.52")
    );
}

#[test]
fn a_build_without_a_test_run_gives_its_compile_only() {
    let log = "    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1h 02m 03s\n";
    assert_eq!(note(log).as_deref(), Some("compile 3723 s"));
}

#[test]
fn a_log_without_times_gives_no_note() {
    assert_eq!(note("sent 12 bytes\n"), None);
}
