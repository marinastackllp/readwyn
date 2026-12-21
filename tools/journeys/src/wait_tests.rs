use super::*;

#[test]
fn a_condition_that_holds_at_the_third_read_ends_the_wait() {
    let mut reads = 0;
    let value = until(Duration::from_secs(5), Duration::from_millis(1), || {
        reads += 1;
        if reads == 3 {
            Ok(reads)
        } else {
            Err("not yet".into())
        }
    });
    assert_eq!(value, Ok(3));
}

#[test]
fn a_condition_that_never_holds_fails_with_its_last_reason() {
    let mut reads = 0;
    let start = Instant::now();
    let value: Result<(), String> =
        until(Duration::from_millis(50), Duration::from_millis(5), || {
            reads += 1;
            Err(format!("read {reads}"))
        });
    let error = value.unwrap_err();
    assert!(start.elapsed() >= Duration::from_millis(50));
    assert!(error.contains(&format!("read {reads}")), "{error}");
    assert!(error.starts_with("after "), "{error}");
}

#[test]
fn a_condition_that_holds_at_once_does_not_sleep() {
    let start = Instant::now();
    let value = until(Duration::from_secs(5), Duration::from_secs(5), || {
        Ok::<_, String>(1)
    });
    assert_eq!(value, Ok(1));
    assert!(start.elapsed() < Duration::from_secs(1));
}
