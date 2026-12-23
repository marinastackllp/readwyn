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
        eprintln!("deadlock check: {} cycles of locks", cycles.len());
        for (index, cycle) in cycles.iter().enumerate() {
            eprintln!("cycle {index}:");
            for thread in cycle {
                eprintln!("thread {:?}:\n{:?}", thread.thread_id(), thread.backtrace());
            }
        }
        std::process::abort();
    }
}
