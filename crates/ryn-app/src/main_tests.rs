use super::*;

fn args(list: &[&str]) -> Vec<OsString> {
    list.iter().map(OsString::from).collect()
}

#[test]
fn the_app_opens_the_page_of_open_or_of_a_readwyn_link() {
    let cwd = Path::new("/home/me");
    let open = args(&["readwyn", "--open", "readwyn://server"]);
    assert_eq!(urls_to_open(&open, cwd), ["readwyn://server"]);
    let link = args(&["/usr/bin/readwyn", "readwyn://server/pair"]);
    assert_eq!(urls_to_open(&link, cwd), ["readwyn://server/pair"]);
    assert!(urls_to_open(&args(&["readwyn"]), cwd).is_empty());
}

#[test]
fn the_app_opens_each_file_of_its_arguments() {
    let cwd = Path::new("/home/me/Books");
    let files = args(&[
        "readwyn",
        "file:///tmp/a%20b.epub",
        "/tmp/c.mobi",
        "relative/d.pdf",
        "--open",
        "file:///tmp/e.cbz",
    ]);
    assert_eq!(
        urls_to_open(&files, cwd),
        [
            "file:///tmp/a%20b.epub",
            "file:///tmp/c.mobi",
            "file:///home/me/Books/relative/d.pdf",
            "file:///tmp/e.cbz",
        ]
    );
}

#[cfg(unix)]
#[test]
fn the_app_opens_a_file_whose_name_is_not_unicode() {
    use std::os::unix::ffi::OsStringExt;
    let mut start = args(&["readwyn"]);
    start.push(OsString::from_vec(b"caf\xe9.epub".to_vec()));
    assert_eq!(
        urls_to_open(&start, Path::new("/home/me")),
        ["file:///home/me/caf%E9.epub"]
    );
}

#[cfg(target_os = "linux")]
#[test]
fn the_app_ends_with_status_0_and_runs_no_exit_handler() {
    const CHILD: &str = "RYN_APP_END_TEST_CHILD";
    extern "C" fn crash() {
        std::process::abort();
    }
    if std::env::var_os(CHILD).is_some() {
        // SAFETY: `crash` takes no argument and does not unwind.
        assert_eq!(unsafe { libc::atexit(crash) }, 0);
        end_without_exit_handlers();
    }
    let test = "tests::the_app_ends_with_status_0_and_runs_no_exit_handler";
    let end = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture"])
        .env(CHILD, "1")
        .output()
        .unwrap();
    assert_eq!(end.status.code(), Some(0), "{end:?}");
    let said = String::from_utf8_lossy(&end.stdout);
    assert!(
        !said.contains("test result"),
        "the child did not end: {said}"
    );
}
