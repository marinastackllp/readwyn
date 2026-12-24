use super::*;

#[test]
fn a_run_starts_without_the_packages_the_certificate_and_the_stage_of_an_earlier_run() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("windows-package");
    remove_earlier_run(&out).unwrap();
    fs::create_dir_all(out.join("stage")).unwrap();
    for file in [
        "Readwyn_0.1.0.0_x64.msix",
        "Readwyn_0.1.0.3_x64-test.msix",
        "readwyn-test.cer",
        "stage/readwyn.exe",
    ] {
        fs::write(out.join(file), "old").unwrap();
    }
    remove_earlier_run(&out).unwrap();
    assert_eq!(names(&out).unwrap(), Vec::<String>::new());
}
