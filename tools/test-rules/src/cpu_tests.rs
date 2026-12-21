use std::time::Duration;

use super::*;

/// A fixed amount of work for one thread: about 50 ms of a CPU in a debug build.
fn work() -> u64 {
    let mut n = 0u64;
    for i in 0..20_000_000u64 {
        n = std::hint::black_box(n.wrapping_add(i));
    }
    n
}

/// The CPU time of `clock` that `f` takes.
fn cost_on(clock: fn() -> Duration, f: impl FnOnce()) -> Duration {
    let before = clock();
    f();
    clock().saturating_sub(before)
}

fn four_threads_of_work() {
    let threads: Vec<_> = (0..4).map(|_| std::thread::spawn(work)).collect();
    for thread in threads {
        thread.join().unwrap();
    }
}

#[test]
fn a_sleep_takes_no_cpu_time() {
    let cpu = cost_on(thread_cpu_time, || {
        std::thread::sleep(Duration::from_millis(300))
    });
    assert!(cpu < Duration::from_millis(100), "{cpu:?}");
}

/// The thread measure leaves out the other threads: `cargo test` runs the other tests of
/// the binary as threads of the same process.
#[test]
fn the_thread_measure_leaves_out_other_threads() {
    let inline = cost_on(thread_cpu_time, || {
        work();
    });
    let waited = cost_on(thread_cpu_time, four_threads_of_work);
    assert!(inline > Duration::ZERO);
    assert!(waited < inline, "{waited:?} waiting, {inline:?} working");
}

/// The process measure counts the threads that the work starts: it is at least the sum of
/// the thread measures of four threads of work in the same span. Under `cargo test` the
/// other tests of the binary add to the process measure, never take from it. The test
/// compares no two spans: under load, the CPU time of the same work moved by more than two
/// times from one span to the next (a gate of 2026-12-18).
#[test]
fn the_process_measure_counts_every_thread() {
    let before = process_cpu_time();
    let threads: Vec<_> = (0..4)
        .map(|_| {
            std::thread::spawn(|| {
                cost_on(thread_cpu_time, || {
                    work();
                })
            })
        })
        .collect();
    let each: Vec<Duration> = threads.into_iter().map(|t| t.join().unwrap()).collect();
    let process = process_cpu_time().saturating_sub(before);
    let sum: Duration = each.iter().sum();
    assert!(each.iter().all(|t| *t > Duration::ZERO), "{each:?}");
    // The clocks of the kernel count in ticks of the scheduler: allow one millisecond.
    assert!(
        process + Duration::from_millis(1) >= sum,
        "{process:?} for the process, {each:?} for the four threads"
    );
}

/// The runs of `per_run` take at least 250 ms of CPU time, so the mean of a short work is
/// never 0.
#[test]
fn per_run_gives_the_mean_of_enough_runs() {
    let mut runs = 0;
    let one = per_run(|| {
        runs += 1;
        std::hint::black_box(work());
    });
    assert!(runs >= 3, "{runs}");
    assert!(one > Duration::ZERO);
    assert!(one * runs >= Duration::from_millis(250), "{one:?} x {runs}");
}

#[test]
fn nextest_runs_each_test_in_a_process_of_its_own() {
    let nextest = std::env::var_os("NEXTEST").is_some();
    assert_eq!(process_per_test(), nextest);
}

#[test]
fn work_within_its_budget_gives_its_result() {
    assert_eq!(within(Duration::from_secs(10), "the sum", || 2 + 2), 4);
}

/// A sleep takes no CPU time. Under nextest, only the clock ends it after many times its
/// budget: a work that waits on a lock or a channel is no hang. Without nextest, the budget
/// holds on the clock too, so the same wait fails.
#[test]
fn a_wait_is_work_only_without_nextest() {
    let wait = || {
        within(Duration::from_millis(100), "the wait", || {
            std::thread::sleep(Duration::from_millis(300));
            7
        })
    };
    if process_per_test() {
        assert_eq!(wait(), 7);
    } else {
        let failed = std::panic::catch_unwind(wait).expect_err("the wait passed its budget");
        let message = failed.downcast_ref::<String>().cloned().unwrap_or_default();
        assert!(message.contains("on the clock"), "{message}");
    }
}

/// Without nextest, the work that a work starts on another thread counts on the clock.
#[test]
fn the_work_of_another_thread_counts_on_the_clock_without_nextest() {
    let other_thread = || {
        within(
            Duration::from_millis(50),
            "the work of another thread",
            || {
                std::thread::spawn(|| {
                    for _ in 0..20 {
                        work();
                    }
                })
                .join()
                .unwrap();
            },
        )
    };
    if process_per_test() {
        let failed = std::panic::catch_unwind(other_thread).expect_err("the work passed");
        let message = failed.downcast_ref::<String>().cloned().unwrap_or_default();
        assert!(message.contains("of CPU time of the process"), "{message}");
    } else {
        let failed = std::panic::catch_unwind(other_thread).expect_err("the work passed");
        let message = failed.downcast_ref::<String>().cloned().unwrap_or_default();
        assert!(message.contains("on the clock"), "{message}");
    }
}

/// Over a budget of 1 ns, the CPU measure fails the work, and without nextest the clock
/// may fail it first.
#[test]
#[should_panic(expected = "the sum")]
fn work_over_its_budget_fails() {
    within(Duration::from_nanos(1), "the sum", work);
}

#[test]
#[should_panic(expected = "a panic of the work")]
fn a_panic_of_the_work_is_the_panic_of_the_test() {
    within(Duration::from_secs(10), "the work", || -> u64 {
        panic!("a panic of the work")
    });
}

#[test]
fn work_on_a_large_stack_gives_its_result() {
    let out = within_on_stack(
        64 * 1024 * 1024,
        Duration::from_secs(10),
        "the array",
        || {
            let big = [1u8; 16 * 1024 * 1024];
            std::hint::black_box(&big)
                .iter()
                .map(|&b| u64::from(b))
                .sum::<u64>()
        },
    );
    assert_eq!(out, 16 * 1024 * 1024);
}

/// Under nextest, the measure counts the threads that the work starts; without nextest it
/// is the clock, which also counts them.
#[test]
fn the_measure_counts_the_threads_that_the_work_starts() {
    let (inline, one) = measure(work);
    let ((), four) = measure(four_threads_of_work);
    std::hint::black_box(inline);
    assert!(
        one > Duration::ZERO && four > Duration::ZERO,
        "{one:?} {four:?}"
    );
    if process_per_test() {
        // The four threads of work are at least the work of one, whatever the load.
        assert!(
            four >= one / 2,
            "{four:?} for four threads, {one:?} for one"
        );
    }
}

/// Under nextest, a work over its budget fails while it runs: a work of about an hour of
/// CPU time over a budget of 100 ms fails within seconds.
#[test]
fn a_work_over_its_budget_fails_before_it_ends_under_nextest() {
    if !process_per_test() {
        // Without nextest the clock fails the work after its budget too.
        let failed = std::panic::catch_unwind(|| {
            within(Duration::from_millis(100), "the long sum", || {
                for _ in 0..100_000 {
                    work();
                }
            })
        });
        assert!(failed.is_err());
        return;
    }
    let started = std::time::Instant::now();
    let failed = std::panic::catch_unwind(|| {
        within(Duration::from_millis(100), "the long sum", || {
            for _ in 0..100_000 {
                work();
            }
        })
    })
    .expect_err("the long sum passed its budget");
    let message = failed.downcast_ref::<String>().cloned().unwrap_or_default();
    assert!(message.contains("did not end, over"), "{message}");
    assert!(
        started.elapsed() < Duration::from_secs(30),
        "{:?}",
        started.elapsed()
    );
}
