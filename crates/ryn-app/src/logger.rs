// Not UI text: the log is for developers.

use std::io::Write;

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
