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
fn mut_local_change_at_last_synced_is_not_new() {
    let result = plan(
        &local_state(),
        ts(10),
        Some(&remote(remote_state(), ts(5))),
        ts(10),
        None,
    );
    assert_eq!(result, SyncPlan::default());
}

#[test]
fn mut_remote_change_at_last_synced_is_not_new() {
    let result = plan(
        &local_state(),
        ts(5),
        Some(&remote(remote_state(), ts(10))),
        ts(10),
        None,
    );
    assert_eq!(result, SyncPlan::default());
}
