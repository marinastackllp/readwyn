//! The wait of a step: a condition read again and again until it holds or the deadline
//! passes. No step sleeps for a fixed time (`docs/journeys.md`, "Rules").

use std::time::{Duration, Instant};

/// The deadline of one step (`docs/journeys.md`, "Limits"). A step that waits longer
/// fails, with the reason of its last read.
pub const STEP_LIMIT: Duration = Duration::from_secs(10);

/// The deadline of a start of the app or of a quit: the first start of a VM reads the fonts
/// and the GPU driver from a cold disk.
pub const START_LIMIT: Duration = Duration::from_secs(30);

/// The time between two reads of a condition.
pub const POLL: Duration = Duration::from_millis(100);

/// Reads `probe` each `poll` until it gives a value, for at most `limit`. `probe` gives
/// `Err(reason)` while the condition does not hold. At the deadline the wait fails with
/// the last reason and the time that it waited.
pub fn until<T>(
    limit: Duration,
    poll: Duration,
    mut probe: impl FnMut() -> Result<T, String>,
) -> Result<T, String> {
    let start = Instant::now();
    loop {
        let reason = match probe() {
            Ok(value) => return Ok(value),
            Err(reason) => reason,
        };
        if start.elapsed() >= limit {
            return Err(format!(
                "after {:.1} s: {reason}",
                start.elapsed().as_secs_f64()
            ));
        }
        std::thread::sleep(poll);
    }
}

#[cfg(test)]
#[path = "wait_tests.rs"]
mod tests;
