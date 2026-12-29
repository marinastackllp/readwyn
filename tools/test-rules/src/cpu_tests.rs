use std::time::Duration;

use super::*;

fn work() -> u64 {
    let mut n = 0u64;
    for i in 0..20_000_000u64 {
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
        std::thread::sleep(Duration::from_millis(300))
    });
    assert!(cpu < Duration::from_millis(100), "{cpu:?}");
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
        assert!(
            four >= one / 2,
            "{four:?} for four threads, {one:?} for one"
        );
    }
}

#[test]
fn a_work_over_its_budget_fails_before_it_ends_under_nextest() {
    if !process_per_test() {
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

fn pairs(numbers: &[u64], all: bool) -> u64 {
    let second = if all { numbers } else { &numbers[..1] };
    let one = |a: &u64| {
        second
            .iter()
            .map(|b| std::hint::black_box(a ^ b))
            .sum::<u64>()
    };
    numbers.iter().map(one).sum()
}

#[test]
fn a_work_that_grows_with_its_input_is_linear() {
    let numbers = |size: usize| vec![1u64; size];
    assert_linear("one pair of each number", 2_000, numbers, |n| {
        pairs(&n, false)
    });
}

#[test]
#[should_panic(expected = "each pair of the numbers grows with the square of its input")]
fn a_work_that_grows_with_the_square_of_its_input_is_not_linear() {
    let numbers = |size: usize| vec![1u64; size];
    assert_linear("each pair of the numbers", 200, numbers, |n| {
        pairs(&n, true)
    });
}
