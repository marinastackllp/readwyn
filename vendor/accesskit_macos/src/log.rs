// Readwyn: a log of the questions of a screen reader (READWYN.md, "The search of the rotor").
//
// In a debug build, if `RYN_AX_LOG` names a file, the adapter appends one line to it for
// each parameterized attribute, each attribute that has no method of its own, and each
// search that a client asks. The check of the rotor reads it to see what VoiceOver sends.

use std::{fs::OpenOptions, io::Write, path::PathBuf, sync::OnceLock};

fn path() -> Option<&'static PathBuf> {
    static PATH: OnceLock<Option<PathBuf>> = OnceLock::new();
    PATH.get_or_init(|| {
        if cfg!(debug_assertions) {
            std::env::var_os("RYN_AX_LOG").map(PathBuf::from)
        } else {
            None
        }
    })
    .as_ref()
}

/// True if the log is on.
pub(crate) fn enabled() -> bool {
    path().is_some()
}

/// Append the line that `line` makes, if the log is on.
pub fn log(line: impl FnOnce() -> String) {
    let Some(path) = path() else {
        return;
    };
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{}", line());
    }
}
