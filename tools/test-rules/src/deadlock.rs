use std::fmt::Write as _;
use std::io::Write as _;
use std::sync::Once;
use std::time::Duration;

const EVERY: Duration = Duration::from_millis(500);

pub fn start() {
    static STARTED: Once = Once::new();
    STARTED.call_once(|| {
        let _ = std::thread::Builder::new()
            // Not UI text: the name of a thread.
            .name("deadlock check".to_owned())
            .spawn(watch);
    });
}

fn watch() {
    loop {
        std::thread::sleep(EVERY);
        let cycles = parking_lot::deadlock::check_deadlock();
        if cycles.is_empty() {
            continue;
        }
        let mut report = format!("deadlock check: {} cycles of locks\n", cycles.len());
        for (index, cycle) in cycles.iter().enumerate() {
            let _ = writeln!(report, "cycle {index}:");
            for thread in cycle {
                let _ = writeln!(
                    report,
                    "thread {:?}:\n{:?}",
                    thread.thread_id(),
                    thread.backtrace()
                );
            }
        }
        // libtest captures `eprintln!` of this thread, and an abort loses the captured text.
        let _ = std::io::stderr().write_all(report.as_bytes());
        std::process::abort();
    }
}

#[cfg(test)]
#[path = "deadlock_tests.rs"]
mod tests;
