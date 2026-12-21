use super::*;
use ryn_api::Timestamp;

#[test]
fn a_time_reads_as_how_long_ago() {
    let now = Timestamp(10_000_000_000);
    assert_eq!(ago(now, now), "just now");
    assert_eq!(ago(Timestamp(now.0 - 5 * 60_000), now), "5 min ago");
    assert_eq!(ago(Timestamp(now.0 - 3 * 3_600_000), now), "3 h ago");
    assert_eq!(ago(Timestamp(now.0 - 3 * 86_400_000), now), "3 days ago");
}

#[test]
fn the_connected_macs_are_counted_in_words() {
    // On Linux: "computers" (`ryn_api::system`).
    assert_eq!(
        macs_connected(0),
        ryn_api::system::words("No Macs connected")
    );
    assert_eq!(macs_connected(1), ryn_api::system::words("1 Mac connected"));
    assert_eq!(
        macs_connected(2),
        ryn_api::system::words("2 Macs connected")
    );
}

#[test]
fn a_book_is_away_only_while_the_other_mac_cannot_be_reached() {
    let mut state = ViewState::default();
    assert!(!state.book_away(BookId(1)));
    state.server.connection.state = ryn_api::LinkState::Unreachable;
    assert!(state.book_away(BookId(1)));
    state.library.offline.insert(BookId(1));
    assert!(!state.book_away(BookId(1)));
}
