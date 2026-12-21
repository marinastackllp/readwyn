//! The log of the app on stderr, for a check in a VM: `READWYN_LOG=1` (info and above),
//! or `READWYN_LOG=debug`, `warn`, `error`, or `trace`. Without the variable, no log: GPUI
//! and the crates of Readwyn log their errors (`log_err`), and nothing shows them by default.
//! Each message is one line: the level,
//! the source, and the text. A release build of Windows has no console: run a debug build
//! for its log.
// Not UI text: the log is for developers.

use std::io::Write;

/// The level of the log for the value of `READWYN_LOG`.
pub fn level_of(value: Option<&str>) -> Option<log::LevelFilter> {
    match value?.trim().to_ascii_lowercase().as_str() {
        "" | "0" | "off" => None,
        "1" | "info" => Some(log::LevelFilter::Info),
        "error" => Some(log::LevelFilter::Error),
        "warn" => Some(log::LevelFilter::Warn),
        "debug" => Some(log::LevelFilter::Debug),
        "trace" => Some(log::LevelFilter::Trace),
        _ => Some(log::LevelFilter::Info),
    }
}

/// One line of the log.
pub fn line(level: log::Level, target: &str, message: &str) -> String {
    format!(
        "{} {target}: {message}",
        level.as_str().to_ascii_uppercase()
    )
}

struct Stderr;

impl log::Log for Stderr {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::max_level()
    }

    fn log(&self, record: &log::Record<'_>) {
        if self.enabled(record.metadata()) {
            let text = line(record.level(), record.target(), &record.args().to_string());
            let _ = writeln!(std::io::stderr().lock(), "{text}");
        }
    }

    fn flush(&self) {
        let _ = std::io::stderr().flush();
    }
}

/// Installs the log if `READWYN_LOG` asks for it.
pub fn install() {
    let Some(level) = level_of(std::env::var("READWYN_LOG").ok().as_deref()) else {
        return;
    };
    if log::set_logger(&Stderr).is_ok() {
        log::set_max_level(level);
    }
}

#[cfg(test)]
#[path = "logger_tests.rs"]
mod tests;
