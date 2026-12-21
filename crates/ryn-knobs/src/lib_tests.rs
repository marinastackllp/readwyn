use super::*;

/// A variable that every test process has, so that a read shows the gate and not the
/// environment.
const SET: Knob = Knob("PATH");

#[test]
fn a_build_without_the_knobs_reads_none_also_if_the_variable_is_set() {
    let env = |_: &str| Some(OsString::from("8000"));
    assert_eq!(read(false, PAGE_TURN_MS, env), None);
    assert_eq!(read(true, PAGE_TURN_MS, env), Some(OsString::from("8000")));
}

#[test]
fn a_knob_reads_the_variable_of_its_name() {
    let env = |name: &str| (name == "RYN_PAGE_TURN_MS").then(|| OsString::from("1"));
    assert_eq!(read(true, PAGE_TURN_MS, env), Some(OsString::from("1")));
    assert_eq!(read(true, LANGUAGE, env), None);
}

/// The gate of this test build: a debug build and a build with the feature `on` read the
/// knobs; `cargo test --release -p ryn-knobs` is a build without them and reads none.
#[test]
fn this_build_reads_the_knobs_only_in_a_debug_build_or_with_the_feature() {
    assert_eq!(ON, cfg!(debug_assertions) || cfg!(feature = "on"));
    assert_eq!(SET.var_os().is_some(), ON);
}

#[test]
fn each_knob_has_its_own_name() {
    let mut names: Vec<&str> = ALL.iter().map(|k| k.name()).collect();
    names.sort_unstable();
    let count = names.len();
    names.dedup();
    assert_eq!(names.len(), count, "two knobs share a name");
}
