use std::time::{Duration, Instant};

pub const STEP_LIMIT: Duration = Duration::from_secs(10);

/// The first start of a VM reads the fonts and the GPU driver from a cold disk.
pub const START_LIMIT: Duration = Duration::from_secs(30);

pub const POLL: Duration = Duration::from_millis(100);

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
