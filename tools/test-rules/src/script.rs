//! The stand-in programs of a test: shell scripts that a test writes and then runs, or that
//! the code under test runs, and copies of a program.
//!
//! A test thread that writes a file holds a write handle of it. If another test thread
//! starts a child at that moment, the child carries a copy of the handle until it starts
//! its program, and while any process holds a write handle of a file, the system refuses to
//! run the file ("Text file busy"). So [`write`] lets a child `sh` write the file, and
//! [`copy`] lets a child `cp` copy it: the test process never holds a write handle of it.
//! Windows does not give a handle of `std` to a child, and it runs no `sh` script.

#[cfg(unix)]
use std::io::Write;
use std::path::Path;
use std::process::Command;
#[cfg(unix)]
use std::process::Stdio;

/// Writes `text` to `path` as a program that everybody can run (mode 755). Panics with the
/// path if the write fails.
#[cfg(unix)]
pub fn write(path: &Path, text: &str) {
    // The `--` comes before the mode: the `getopt` of macOS stops at the first operand, so a
    // `--` after `755` is a file name there.
    let mut child = Command::new("sh")
        .args(["-c", "cat > \"$1\" && chmod -- 755 \"$1\"", "sh"])
        .arg(path)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("{}: sh: {e}", path.display()));
    let mut stdin = child.stdin.take().expect("the input of sh");
    stdin
        .write_all(text.as_bytes())
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    drop(stdin);
    let status = child
        .wait()
        .unwrap_or_else(|e| panic!("{}: sh: {e}", path.display()));
    assert!(
        status.success(),
        "{}: sh ended with {status}",
        path.display()
    );
}

/// Copies the program `from` to `to`, to run the copy. Panics with the paths if the copy
/// fails.
pub fn copy(from: &Path, to: &Path) {
    if cfg!(unix) {
        let status = Command::new("cp")
            .arg("--")
            .arg(from)
            .arg(to)
            .status()
            .unwrap_or_else(|e| panic!("cp {}: {e}", to.display()));
        assert!(
            status.success(),
            "cp {} {}: {status}",
            from.display(),
            to.display()
        );
    } else {
        std::fs::copy(from, to)
            .unwrap_or_else(|e| panic!("{} to {}: {e}", from.display(), to.display()));
    }
}

#[cfg(all(test, unix))]
#[path = "script_tests.rs"]
mod tests;
