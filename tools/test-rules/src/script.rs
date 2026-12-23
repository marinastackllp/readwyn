//! A child process writes the file, never the test process. If a test process holds a write handle
//! while another thread starts a child, the child carries a copy of the handle, and the system
//! refuses to run the file ("Text file busy").

#[cfg(unix)]
use std::io::Write;
use std::path::Path;
use std::process::Command;
#[cfg(unix)]
use std::process::Stdio;

#[cfg(unix)]
pub fn write(path: &Path, text: &str) {
    // The `getopt` of macOS stops at the first operand: a `--` after `755` is a file name there.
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
