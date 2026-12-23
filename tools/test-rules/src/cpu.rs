//! A budget of CPU time, because the load of other processes does not add to it.
//! Give a work about ten times the CPU time of a quiet run under nextest: at a load of about 100, a
//! work of 2.4 s took 10 s.
//! `cargo test` runs the tests of a binary as threads of one process, so there only the thread of
//! the work counts, and the budget holds on the clock too.

use std::time::Duration;

/// The T3 server had a load of 30 to 60 on 8 CPUs.
pub const CLOCK_FACTOR: u32 = 12;

const POLL: Duration = Duration::from_millis(50);

/// The start of a thread and the first pages of its memory can wait on a busy machine.
pub const LEAST_CLOCK: Duration = Duration::from_secs(60);

pub fn within<T: Send + 'static>(
    budget: Duration,
    what: &str,
    work: impl FnOnce() -> T + Send + 'static,
) -> T {
    within_on(std::thread::Builder::new(), budget, what, work)
}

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

/// Without nextest the clock, because the measure of the thread misses the threads that the work
/// starts.
pub fn spent() -> Duration {
    if process_per_test() {
        process_cpu_time()
    } else {
        static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        START.get_or_init(std::time::Instant::now).elapsed()
    }
}

pub fn measure<T>(work: impl FnOnce() -> T) -> (T, Duration) {
    let before = spent();
    let out = work();
    (out, spent().saturating_sub(before))
}

const PER_RUN_SUM: Duration = Duration::from_millis(250);

/// Windows counts the CPU time of a thread in ticks of about 15.6 ms: one short run can read 0, and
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

pub fn work_cpu_time() -> Duration {
    if process_per_test() {
        process_cpu_time()
    } else {
        thread_cpu_time()
    }
}

pub fn process_per_test() -> bool {
    std::env::var_os("NEXTEST_EXECUTION_MODE").is_some_and(|mode| mode == "process-per-test")
}

pub fn thread_cpu_time() -> Duration {
    imp::cpu_time(imp::THREAD)
}

pub fn process_cpu_time() -> Duration {
    imp::cpu_time(imp::PROCESS)
}

#[cfg(unix)]
mod imp {
    use std::ffi::{c_int, c_long};
    use std::time::Duration;

    // `time_t` is a `long` on Linux and macOS.
    #[repr(C)]
    struct Timespec {
        tv_sec: c_long,
        tv_nsec: c_long,
    }

    unsafe extern "C" {
        fn clock_gettime(clock: c_int, time: *mut Timespec) -> c_int;
    }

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
