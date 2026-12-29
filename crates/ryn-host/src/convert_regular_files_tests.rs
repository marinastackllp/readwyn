use super::*;

#[cfg(unix)]
#[test]
fn a_file_that_is_no_regular_file_fails_and_does_not_wait() {
    let dir = tempfile::tempdir().unwrap();
    let endless = dir.path().join("endless.mobi");
    std::os::unix::fs::symlink("/dev/urandom", &endless).unwrap();
    let pipe = dir.path().join("pipe.mobi");
    let status = std::process::Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .unwrap();
    assert!(status.success());
    for path in [endless, pipe] {
        assert!(
            matches!(
                convert_stored(&path),
                Ok(Outcome::Failed(ConversionFailure::FileDoesNotRead))
            ),
            "{}",
            path.display()
        );
    }
}
