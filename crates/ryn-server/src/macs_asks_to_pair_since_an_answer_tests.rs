//! The cap on the requests to pair since the owner last answered one ([`MAX_ASKS`],
//! `docs/security.md`): a peer in the middle that asks again and again for a new pairing
//! number gets at most [`MAX_ASKS`] numbers for each answer of the owner.

use super::*;
use ryn_protocol::keys::HybridKey;

const T: Timestamp = Timestamp(1_800_000_000_000);

fn at(ms: i64) -> Timestamp {
    Timestamp(T.0 + ms)
}

fn macs() -> (tempfile::TempDir, Macs) {
    let dir = tempfile::tempdir().unwrap();
    let macs = Macs::load(&dir.path().join("macs.json")).unwrap();
    (dir, macs)
}

/// Asks [`MAX_ASKS`] times as Mac `id` with `key` from `address`, starting at `start`
/// ms: each ask replaces the waiting request with a new number.
fn ask_to_the_cap(macs: &mut Macs, id: &str, key: &PublicKey, address: &str, start: i64) {
    for i in 0..MAX_ASKS {
        assert_eq!(
            macs.ask(
                id,
                "Mac",
                address,
                key,
                &format!("{i:06}"),
                at(start + i64::from(i))
            ),
            Asked::Waits,
            "ask {i} of {MAX_ASKS}"
        );
    }
}

#[test]
fn sec_asks_to_pair_over_the_cap_are_refused_until_the_owner_answers() {
    let (_dir, mut macs) = macs();
    let key = HybridKey::generate().public();
    ask_to_the_cap(&mut macs, "b", &key, "192.168.1.66", 0);
    // The same Mac ID with the same key: it would replace its request with a new number.
    assert_eq!(
        macs.ask("b", "Mac", "192.168.1.66", &key, "999999", at(1000)),
        Asked::Full
    );
    // A new Mac ID from another address counts against the same cap.
    let other = HybridKey::generate().public();
    assert_eq!(
        macs.ask("c", "Mac C", "10.0.0.1", &other, "1", at(1001)),
        Asked::Full
    );
    // The refused asks left the waiting request as it was.
    let waiting = macs.list(at(1002)).requests;
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].number, format!("{:06}", MAX_ASKS - 1));

    // The owner denies the request: the count starts again.
    macs.answer("b", false, Level::Reading, at(1003)).unwrap();
    ask_to_the_cap(&mut macs, "c", &other, "10.0.0.1", 2000);
    assert_eq!(
        macs.ask("c", "Mac C", "10.0.0.1", &other, "1", at(3000)),
        Asked::Full
    );
    // The owner allows it: the count starts again too.
    macs.answer("c", true, Level::Reading, at(3001)).unwrap();
    assert_eq!(
        macs.ask("b", "Mac", "192.168.1.66", &key, "1", at(3002)),
        Asked::Waits
    );
}

#[test]
fn sec_the_count_of_asks_to_pair_starts_again_a_day_after_its_first_ask() {
    let (_dir, mut macs) = macs();
    let key = HybridKey::generate().public();
    ask_to_the_cap(&mut macs, "b", &key, "192.168.1.66", 0);
    assert_eq!(
        macs.ask(
            "b",
            "Mac",
            "192.168.1.66",
            &key,
            "1",
            at(REQUEST_LIFETIME_MS - 1)
        ),
        Asked::Full
    );
    assert_eq!(
        macs.ask(
            "b",
            "Mac",
            "192.168.1.66",
            &key,
            "1",
            at(REQUEST_LIFETIME_MS)
        ),
        Asked::Waits
    );
}

#[test]
fn sec_an_ask_that_does_not_wait_does_not_count() {
    let (_dir, mut macs) = macs();
    let key = HybridKey::generate().public();
    let other = HybridKey::generate().public();
    macs.ask("b", "Mac", "192.168.1.66", &key, "1", T);
    // Requests of the same Mac ID with another key are refused (`Asked::Taken`) and
    // store nothing.
    for i in 0..2 * MAX_ASKS {
        assert_eq!(
            macs.ask("b", "Mac", "10.0.0.1", &other, "2", at(i64::from(i) + 1)),
            Asked::Taken
        );
    }
    assert_eq!(
        macs.ask("b", "Mac", "192.168.1.66", &key, "3", at(1000)),
        Asked::Waits
    );
}
