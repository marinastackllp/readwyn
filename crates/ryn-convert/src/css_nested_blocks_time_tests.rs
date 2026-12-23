use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use ryn_test_rules::cpu::per_run;

use super::*;

fn nested_rules(depth: usize) -> String {
    let mut css = "a{".repeat(depth);
    css.push_str(&"}".repeat(depth));
    css
}

fn best_time(depth: usize) -> Duration {
    let css = nested_rules(depth);
    per_run(|| {
        std::hint::black_box(clean(std::hint::black_box(&css)));
    })
}

#[test]
fn sec_css_clean_nested_blocks_scale_linearly() {
    let (done, finished) = mpsc::channel();
    thread::Builder::new()
        .stack_size(256 * 1024 * 1024)
        .spawn(move || {
            let _ = best_time(500);
            let small = best_time(1_500);
            let large = best_time(6_000);
            let _ = done.send((small, large));
        })
        .expect("a thread");
    let (small, large) = finished
        .recv_timeout(Duration::from_secs(60))
        .expect("the cleaner did not end within 60 s");
    let ratio = large.as_secs_f64() / small.as_secs_f64().max(1e-6);
    assert!(
        ratio < 8.0,
        "4 times the nesting depth took {ratio:.1} times as long \
         ({small:?} for 1,500 levels, {large:?} for 6,000 levels): \
         the work of the CSS cleaner grows with the square of the size of the sheet"
    );
}
