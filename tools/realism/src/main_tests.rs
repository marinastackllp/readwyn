use super::*;

#[test]
fn a_check_against_a_baseline_file_that_is_missing_is_an_error_that_names_it() {
    let dir = tempfile::tempdir().unwrap();
    let scores = dir.path().join("scores.json");
    std::fs::write(&scores, "{}").unwrap();
    let error = check(&scores, &dir.path().join("missing.json")).unwrap_err();
    assert!(error.contains("missing.json"), "{error}");
}
