use super::*;

const KEY: Option<&str> = Some("kobo:1");

/// The choice begins after the read of the options of `kobo:1`, or its store is open before it.
fn is_missed(choice: Option<&str>) -> [bool; 2] {
    let orders = DeviceOptionOrders::default();
    let read = orders.begin_read(KEY);
    let turn = orders.of(choice).next();
    let during = orders.begin_read(KEY);
    turn.store(|| Ok(())).unwrap();
    assert!(orders.begin_read(KEY).has_last_choice());
    [read, during].map(|read| !read.has_last_choice())
}

#[test]
fn a_read_misses_a_choice_for_the_same_e_reader_and_for_the_defaults() {
    assert_eq!(is_missed(KEY), [true; 2]);
    assert_eq!(is_missed(None), [true; 2]);
    assert_eq!(is_missed(Some("kobo:2")), [false; 2]);
}
