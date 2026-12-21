//! The measure of a test with a time budget (`docs/build-and-test.md`, "Tests with a time
//! budget"): the CPU time of the work, not the time of the clock.
//!
//! The gate runs while the builds and the tests of other sessions use the same server. A
//! test that compares the time of the clock with a budget measures that load too. Other
//! processes do not add to the CPU time of the work, so a budget of CPU time fails only on
//! the cost of the work.
//!
//! - [`within`] counts the CPU time of the whole process when nextest runs the test in a
//!   process of its own: also the threads that the work starts (`ryn_convert::convert`
//!   converts on a thread of its own, and some steps on many). `cargo test` runs the tests
//!   of a binary as threads of one process, whose work would count too: there it counts
//!   only the thread of the work, and misses the threads that the work starts. So without
//!   nextest the budget holds on the clock too, as before the CPU measure: the Mac and the
//!   Windows runs use `cargo test`, and a work on other threads still fails there if it is
//!   slow.
//! - A budget is a sum over the threads of the work: give it about ten times the CPU time
//!   of a quiet run under nextest. The CPU time grows under load, because the threads of
//!   other processes share the caches and the cores: at a load of about 100 on the server,
//!   a work of 2.4 s took 10 s (2026-12-18). Give the work an input large enough that a
//!   quadratic cost takes many times the budget.
//! - A ratio of two sizes of a work that runs on one thread only measures each size with
//!   [`thread_cpu_time`] or [`work_cpu_time`].
//! - The comment of the test gives the CPU time of a quiet run and the budget.

use std::time::Duration;

/// How many times its budget of CPU time the work of [`within`] may take on the clock
/// before the test fails as a hang. On 2026-12-18 the T3 server had a load of 30 to 60 on
/// 8 CPUs.
pub const CLOCK_FACTOR: u32 = 12;

/// How often [`within`] reads the CPU time of the process while it waits for the work.
const POLL: Duration = Duration::from_millis(50);

/// The least time on the clock that [`within`] waits for a short budget: the start of a
/// thread and the first pages of its memory can wait on a busy machine.
pub const LEAST_CLOCK: Duration = Duration::from_secs(60);

/// Runs `work` on a thread of its own, and gives its result if it took less than `budget`
/// of CPU time ([`work_cpu_time`]). A work that takes the budget or more fails the test,
/// and the message names `what` and the CPU time. Under nextest, the wait reads the CPU
/// time of the process every 50 ms, and fails the test as soon as the work passes its
/// budget: a quadratic fault fails after its budget, not after it ends. A work that does not end
/// within [`CLOCK_FACTOR`] times the budget on the clock (at least [`LEAST_CLOCK`]) fails
/// the test as a hang. Without nextest, the thread measure misses the threads that the work
/// starts, so a work that does not end within the budget on the clock fails too. The thread
/// of a work that fails so goes on until the process ends. A panic of the work is the panic
/// of the test.
pub fn within<T: Send + 'static>(
    budget: Duration,
    what: &str,
    work: impl FnOnce() -> T + Send + 'static,
) -> T {
    within_on(std::thread::Builder::new(), budget, what, work)
}

/// [`within`] on a thread of `stack` bytes of stack, for a work that recurses deep.
pub fn within_on_stack<T: Send + 'static>(
    stack: usize,
    budget: Duration,
    what: &str,
    work: impl FnOnce() -> T + Send + 'static,
) -> T {
    within_on(
        std::thread::Builder::new().stack_size(stack),
        budget,
        what,
        work,
    )
}

fn within_on<T: Send + 'static>(
    thread: std::thread::Builder,
    budget: Duration,
    what: &str,
    work: impl FnOnce() -> T + Send + 'static,
) -> T {
    let whole_process = process_per_test();
    // Under nextest, the CPU time of the process before the work: the wait below fails a
    // work as soon as it passes its budget, not only when it ends.
    let start = whole_process.then(process_cpu_time);
    let (sender, receiver) = std::sync::mpsc::channel();
    let thread = thread
        .spawn(move || {
            let before = work_cpu_time();
            let out = work();
            let _ = sender.send((out, work_cpu_time().saturating_sub(before)));
        })
        .expect("the thread of the work starts");
    let clock = if whole_process {
        (budget * CLOCK_FACTOR).max(LEAST_CLOCK)
    } else {
        budget
    };
    let of = if whole_process {
        "the process"
    } else {
        "its thread"
    };
    let deadline = std::time::Instant::now() + clock;
    let received = loop {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        match receiver.recv_timeout(left.min(POLL)) {
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) if !left.is_zero() => {
                if let Some(start) = start {
                    let cpu = process_cpu_time().saturating_sub(start);
                    assert!(
                        cpu < budget,
                        "{what} took {cpu:?} of CPU time of {of} and did not end, over {budget:?}"
                    );
                }
            }
            other => break other,
        }
    };
    match received {
        Ok((out, cpu)) => {
            // The log of the test shows how much of its budget the work took.
            eprintln!("{what}: {cpu:?} of CPU time of {of}, budget {budget:?}");
            assert!(
                cpu < budget,
                "{what} took {cpu:?} of CPU time of {of}, over {budget:?}"
            );
            out
        }
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
            if whole_process {
                panic!("{what} did not end within {clock:?} on the clock")
            }
            panic!(
                "{what} did not end within its budget of {budget:?} on the clock: without \
                 nextest, the threads that the work starts do not count in its CPU time, so the \
                 budget holds on the clock too"
            )
        }
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => match thread.join() {
            Err(panic) => std::panic::resume_unwind(panic),
            Ok(()) => unreachable!("the thread of the work ended without its result"),
        },
    }
}

/// The cost so far, for a budget of a work on this thread: under nextest the CPU time of
/// the process, also of the threads that the work starts (for example the helper
/// connections of `ryn-store`, which read a list of 2,000 books or more on 3 threads);
/// without nextest the time of the clock since the first call, because the measure of the
/// thread would miss those threads. The difference of two calls is the cost of the work
/// between them.
pub fn spent() -> Duration {
    if process_per_test() {
        process_cpu_time()
    } else {
        static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        START.get_or_init(std::time::Instant::now).elapsed()
    }
}

/// Runs `work` on this thread, and gives its result and its cost ([`spent`]). Use it where
/// the work borrows from the test; else [`within`].
pub fn measure<T>(work: impl FnOnce() -> T) -> (T, Duration) {
    let before = spent();
    let out = work();
    (out, spent().saturating_sub(before))
}

/// The least CPU time of the runs of [`per_run`].
const PER_RUN_SUM: Duration = Duration::from_millis(250);

/// The CPU time of one run of `work` on this thread, for a ratio of two sizes: the mean of
/// as many runs as take 250 ms of CPU time or more, and at least 3. Windows counts the CPU
/// time of a thread in ticks of about 15.6 ms, so one run of a few milliseconds can read 0;
/// a sum of 250 ms reads within a tenth.
pub fn per_run(mut work: impl FnMut()) -> Duration {
    let start = thread_cpu_time();
    let mut runs = 0u32;
    loop {
        work();
        runs += 1;
        let spent = thread_cpu_time().saturating_sub(start);
        if runs >= 3 && spent >= PER_RUN_SUM {
            return spent / runs;
        }
    }
}

/// The measure of [`within`]: [`process_cpu_time`] if nextest runs this test in a process
/// of its own, else [`thread_cpu_time`].
pub fn work_cpu_time() -> Duration {
    if process_per_test() {
        process_cpu_time()
    } else {
        thread_cpu_time()
    }
}

/// True if this process runs one test only: nextest sets `NEXTEST_EXECUTION_MODE` to
/// `process-per-test`.
pub fn process_per_test() -> bool {
    std::env::var_os("NEXTEST_EXECUTION_MODE").is_some_and(|mode| mode == "process-per-test")
}

/// The CPU time that this thread used since its start.
pub fn thread_cpu_time() -> Duration {
    imp::cpu_time(imp::THREAD)
}

/// The CPU time that the threads of this process used since its start.
pub fn process_cpu_time() -> Duration {
    imp::cpu_time(imp::PROCESS)
}

#[cfg(unix)]
mod imp {
    use std::ffi::{c_int, c_long};
    use std::time::Duration;

    // The crate has no dependencies (`lib.rs`), so it declares the one call of the C
    // library that it needs. `time_t` is a `long` on Linux and macOS.
    #[repr(C)]
    struct Timespec {
        tv_sec: c_long,
        tv_nsec: c_long,
    }

    unsafe extern "C" {
        fn clock_gettime(clock: c_int, time: *mut Timespec) -> c_int;
    }

    /// `CLOCK_THREAD_CPUTIME_ID` and `CLOCK_PROCESS_CPUTIME_ID`.
    #[cfg(target_os = "macos")]
    pub const THREAD: c_int = 16;
    #[cfg(target_os = "macos")]
    pub const PROCESS: c_int = 12;
    #[cfg(not(target_os = "macos"))]
    pub const THREAD: c_int = 3;
    #[cfg(not(target_os = "macos"))]
    pub const PROCESS: c_int = 2;

    pub fn cpu_time(clock: c_int) -> Duration {
        let mut time = Timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: `time` is a valid out parameter for the call.
        let status = unsafe { clock_gettime(clock, &mut time) };
        assert_eq!(status, 0, "clock_gettime of a CPU time failed");
        Duration::new(time.tv_sec as u64, time.tv_nsec as u32)
    }
}

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;
    use std::time::Duration;

    #[repr(C)]
    #[derive(Default)]
    struct FileTime {
        low: u32,
        high: u32,
    }

    impl FileTime {
        /// The time in units of 100 ns.
        fn ticks(&self) -> u64 {
            (u64::from(self.high) << 32) | u64::from(self.low)
        }
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThread() -> *mut c_void;
        fn GetCurrentProcess() -> *mut c_void;
        fn GetProcessTimes(
            process: *mut c_void,
            creation: *mut FileTime,
            exit: *mut FileTime,
            kernel: *mut FileTime,
            user: *mut FileTime,
        ) -> i32;
        fn GetThreadTimes(
            thread: *mut c_void,
            creation: *mut FileTime,
            exit: *mut FileTime,
            kernel: *mut FileTime,
            user: *mut FileTime,
        ) -> i32;
    }

    pub const THREAD: bool = false;
    pub const PROCESS: bool = true;

    pub fn cpu_time(process: bool) -> Duration {
        let mut times: [FileTime; 4] = Default::default();
        let [creation, exit, kernel, user] = &mut times;
        // SAFETY: the pseudo handles of the current thread and process need no close, and
        // the four times are valid out parameters.
        let ok = unsafe {
            if process {
                GetProcessTimes(GetCurrentProcess(), creation, exit, kernel, user)
            } else {
                GetThreadTimes(GetCurrentThread(), creation, exit, kernel, user)
            }
        };
        assert_ne!(ok, 0, "GetThreadTimes or GetProcessTimes failed");
        Duration::from_nanos((kernel.ticks() + user.ticks()) * 100)
    }
}

#[cfg(not(any(unix, windows)))]
mod imp {
    compile_error!("ryn-test-rules measures the CPU time on Unix and Windows only");
}

#[cfg(test)]
#[path = "cpu_tests.rs"]
mod tests;
