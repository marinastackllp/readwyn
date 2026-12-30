use ryn_api::ApiError;

use super::*;

#[test]
fn a_read_has_the_last_choice_only_if_no_store_is_open_or_began_since() {
    let order = StoreOrder::default();
    assert!(order.begin_read().has_last_choice());

    let early = order.begin_read();
    let older = order.next();
    let newer = order.next();
    assert!(!early.has_last_choice());

    let beside = order.begin_read();
    older.store(|| Ok(())).unwrap();
    assert!(!order.begin_read().has_last_choice(), "the newer one waits");
    newer.store(|| Ok(())).unwrap();
    assert!(!beside.has_last_choice());
    assert!(order.begin_read().has_last_choice());
}

#[test]
fn a_store_that_failed_does_not_hold_back_the_next_read() {
    let order = StoreOrder::default();
    let failed = order
        .next()
        .store(|| Err(ApiError::other("The disk is full.")));
    assert!(failed.is_err());
    assert!(order.begin_read().has_last_choice());
}
