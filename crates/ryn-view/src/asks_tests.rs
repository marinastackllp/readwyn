use super::*;

#[test]
fn a_new_request_makes_the_earlier_ones_stale() {
    let mut asks = Asks::default();
    let first = asks.ask();
    assert!(asks.is_latest(first));
    let second = asks.ask();
    assert!(!asks.is_latest(first));
    assert!(asks.is_latest(second));
}

/// After the end of all requests, only a request that is asked later is current.
#[test]
fn the_end_of_all_requests_makes_the_last_one_stale() {
    let mut asks = Asks::default();
    let before = asks.ask();
    asks.end_all();
    assert!(!asks.is_latest(before));
    let after = asks.ask();
    assert!(asks.is_latest(after));
    assert_eq!(asks.last(), after);
}
