use ryn_api::{ReadingStatus, Timestamp};
use ryn_sync::{BookState, RemoteBook, SyncPlan, plan};

fn ts(seconds: i64) -> Option<Timestamp> {
    Some(Timestamp::from_seconds(seconds))
}

fn remote(state: BookState, updated_at: Option<Timestamp>) -> RemoteBook {
    RemoteBook {
        remote_id: "50".to_owned(),
        work_id: None,
        review_id: Some("1001".to_owned()),
        isbn13: None,
        title: "A book".to_owned(),
        authors: vec!["An author".to_owned()],
        state,
        exclusive_shelf: None,
        review_cut: false,
        read_count: 0,
        updated_at,
    }
}

fn local_state() -> BookState {
    BookState {
        status: Some(ReadingStatus::CurrentlyReading),
        shelves: vec!["owned".to_owned()],
        percent_read: Some(30.0),
        ..BookState::default()
    }
}

fn remote_state() -> BookState {
    BookState {
        status: Some(ReadingStatus::Read),
        rating: Some(8),
        ..BookState::default()
    }
}

#[test]
fn mut_only_a_change_after_last_synced_is_new() {
    for (local_at, remote_at) in [
        (ts(5), ts(6)),
        (ts(10), ts(5)),
        (ts(5), ts(10)),
        (None, None),
    ] {
        let remote = remote(remote_state(), remote_at);
        assert_eq!(
            plan(&local_state(), local_at, Some(&remote), ts(10), None),
            SyncPlan::default(),
            "{local_at:?} {remote_at:?}"
        );
    }
}
