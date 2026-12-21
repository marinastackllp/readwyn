use super::*;

#[test]
fn a_quote_doubles_each_single_quote() {
    assert_eq!(quote("it's"), "'it''s'");
    assert_eq!(quote(r"C:\a b"), r"'C:\a b'");
    assert_eq!(quote("$env:X"), "'$env:X'");
}

#[test]
fn the_prelude_reads_the_environment_of_the_machine() {
    let text = with_prelude("Write-Output 1");
    assert!(text.contains("GetEnvironmentVariable(\"Path\", \"Machine\")"));
    assert!(text.ends_with("Write-Output 1\n"));
}

#[test]
fn a_step_goes_on_after_success_and_stops_the_script_at_a_failure() {
    let text = step("cargo", &["build".into()]);
    assert_eq!(
        text,
        "$ErrorActionPreference = \"Continue\"\n& 'cargo' 'build'\nif ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }"
    );
}
