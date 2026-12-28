use super::*;

fn found(files: &[(&str, &str)]) -> Vec<String> {
    let names: Vec<String> = files.iter().map(|(name, _)| (*name).to_owned()).collect();
    faults("crates/p", &names, &|name| name != "window", &|file| {
        files
            .iter()
            .find(|(name, _)| *name == file)
            .map(|(_, text)| (*text).to_owned())
            .expect("the file")
    })
}

#[test]
fn a_second_test_program_of_a_crate_is_a_fault() {
    let one = found(&[
        ("src/lib.rs", ""),
        ("tests/a.rs", ""),
        ("tests/support/mod.rs", ""),
    ]);
    assert_eq!(one, Vec::<String>::new());
    let two = found(&[("tests/a.rs", ""), ("tests/b.rs", "")]);
    assert_eq!(two.len(), 1);
    assert!(two[0].starts_with("crates/p/tests/b.rs "), "{two:?}");
    let beside = found(&[
        ("tests/b.rs", ""),
        ("tests/checks/a.rs", ""),
        ("tests/checks/main.rs", "mod a;"),
    ]);
    assert_eq!(beside.len(), 1, "{beside:?}");
}

#[test]
fn a_program_with_its_own_allocator_or_harness_stays() {
    let kept = found(&[
        ("tests/checks/main.rs", ""),
        (
            "tests/memory.rs",
            "#[global_allocator]\nstatic A: Counting = Counting;",
        ),
        ("tests/window.rs", "fn main() {}"),
    ]);
    assert_eq!(kept, Vec::<String>::new());
}
