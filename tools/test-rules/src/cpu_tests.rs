use std::time::Duration;

use super::*;

/// A few milliseconds, and on Windows more than one tick of the CPU time.
const LOOPS: u64 = if cfg!(windows) { 20_000_000 } else { 500_000 };

fn work() -> u64 {
    let mut n = 0u64;
    for i in 0..LOOPS {
        n = std::hint::black_box(n.wrapping_add(i));
    }
    n
}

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
        std::thread::sleep(Duration::from_millis(60))
    });
    assert!(cpu < Duration::from_millis(30), "{cpu:?}");
}

#[test]
fn the_thread_measure_leaves_out_other_threads() {
    let inline = cost_on(thread_cpu_time, || {
        work();
    });
    let waited = cost_on(thread_cpu_time, four_threads_of_work);
    assert!(inline > Duration::ZERO);
    assert!(waited < inline, "{waited:?} waiting, {inline:?} working");
}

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
    // The clocks of the kernel count in ticks of the scheduler.
    assert!(
        process + Duration::from_millis(1) >= sum,
        "{process:?} for the process, {each:?} for the four threads"
    );
}

#[test]
fn per_run_gives_the_mean_of_enough_runs() {
    let mut runs = 0;
    let before = thread_cpu_time();
    let one = per_run(|| {
        runs += 1;
        std::hint::black_box(work());
    });
    let spent = thread_cpu_time().saturating_sub(before);
    assert!(runs >= 3, "{runs}");
    let sum = one * runs;
    assert!(sum <= spent, "{one:?} x {runs}, {spent:?} in all");
    // The mean loses less than a nanosecond of each run.
    let least = PER_RUN_SUM.saturating_sub(Duration::from_nanos(runs.into()));
    assert!(sum >= least, "{one:?} x {runs}");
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

#[test]
fn a_wait_is_work_only_without_nextest() {
    let wait = || {
        within(Duration::from_millis(50), "the wait", || {
            std::thread::sleep(Duration::from_millis(100));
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

#[test]
fn the_work_of_another_thread_counts_on_the_clock_without_nextest() {
    let other_thread = || {
        within(
            Duration::from_millis(5),
            "the work of another thread",
            || {
                std::thread::spawn(|| {
                    for _ in 0..5 {
                        work();
                    }
                })
                .join()
                .unwrap();
            },
        )
    };
    let failed = std::panic::catch_unwind(other_thread).expect_err("the work passed");
    let message = failed.downcast_ref::<String>().cloned().unwrap_or_default();
    let counts = if process_per_test() {
        "of CPU time of the process"
    } else {
        "on the clock"
    };
    assert!(message.contains(counts), "{message}");
}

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
            let big = std::hint::black_box([7u8; 16 * 1024 * 1024]);
            big[big.len() - 1]
        },
    );
    assert_eq!(out, 7);
}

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
        assert!(four > one, "{four:?} for four threads, {one:?} for one");
    }
}

#[test]
fn a_work_over_its_budget_fails_before_it_ends() {
    let started = std::time::Instant::now();
    let failed = std::panic::catch_unwind(|| {
        within(Duration::from_millis(10), "the endless sum", || {
            loop {
                work();
            }
        })
    })
    .expect_err("the endless sum passed its budget");
    let message = failed.downcast_ref::<String>().cloned().unwrap_or_default();
    let reason = if process_per_test() {
        "did not end, over"
    } else {
        "did not end within its budget"
    };
    assert!(message.contains(reason), "{message}");
    assert!(
        started.elapsed() < Duration::from_secs(30),
        "{:?}",
        started.elapsed()
    );
}

const SMALL: usize = 1_000;

/// Each run takes at least `LEAST_MEASURE`, so each measure is one run. `slowed` gets the size and
/// the number of the earlier runs of that size. The first run of `SMALL` is not measured.
fn assert_linear_under_load(what: &str, growth: fn(u32) -> u32, slowed: fn(usize, u32) -> bool) {
    let now = std::cell::Cell::new(Duration::ZERO);
    let runs = std::cell::RefCell::new(std::collections::HashMap::new());
    assert_linear_on(
        || now.get(),
        what,
        SMALL,
        |size| size,
        |size| {
            let mut runs = runs.borrow_mut();
            let run = runs.entry(size).or_insert(0);
            let load = if slowed(size, *run) { 2.5 } else { 1.0 };
            *run += 1;
            let times = growth((size / SMALL) as u32);
            now.set(now.get() + (LEAST_MEASURE * times).mul_f64(load));
        },
    );
}

#[test]
fn a_work_that_grows_with_its_input_is_linear() {
    assert_linear_under_load("one step of each number", |n| n, |_, _| false);
}

#[test]
#[should_panic(expected = "each pair of the numbers grows with the square of its input")]
fn a_work_that_grows_with_the_square_of_its_input_is_not_linear() {
    assert_linear_under_load("each pair of the numbers", |n| n * n, |_, _| false);
}

#[test]
#[should_panic(expected = "each pair of the numbers grows with the square of its input")]
fn a_square_work_is_not_linear_if_the_load_slows_one_measure_of_the_small_input() {
    assert_linear_under_load(
        "each pair of the numbers",
        |n| n * n,
        |size, run| size == SMALL && run == 1,
    );
}

#[test]
#[should_panic(expected = "each pair of the numbers grows with the square of its input")]
fn a_square_work_is_not_linear_if_the_load_slows_both_small_measures_of_the_first_round() {
    assert_linear_under_load(
        "each pair of the numbers",
        |n| n * n,
        |size, run| size == SMALL && (1..=2).contains(&run),
    );
}

#[test]
fn a_linear_work_is_linear_if_the_load_slows_the_first_measures_of_the_large_input() {
    assert_linear_under_load(
        "one step of each number",
        |n| n,
        |size, run| size > SMALL && run < 5,
    );
}
