use std::path::{Path, PathBuf};

use ryn_api::{ApiResult, PartialBackend};

use super::*;
use crate::sync::actions::load_sync;

const REASON: &str = "The disk could not read or write a file. Check the disk, then try again.";

struct NoCounts;

impl PartialBackend for NoCounts {
    fn sync_counts(&self, _: &LibraryId, _: &Path) -> ApiResult<SyncCounts> {
        Err(ApiError::new(ErrorKind::Io, REASON))
    }
}

fn reader(name: &str) -> DeviceInfo {
    DeviceInfo {
        mount_point: PathBuf::from("/reader"),
        id: Some(name.to_owned()),
        ..Default::default()
    }
}

fn state_with_a_failed_count() -> SyncState {
    let mut state = SyncState::default();
    state.set_devices(vec![reader("kobo:1")]);
    state.counts = Some((PathBuf::from("/reader"), SyncCounts::default()));
    let asked = state.load_request(Some(LibraryId("main".to_owned())));
    let loaded = load_sync(&NoCounts, &asked).unwrap();
    state.apply_load(&asked, loaded);
    state
}

#[test]
fn a_failed_count_gives_its_reason_and_no_count_of_before() {
    let state = state_with_a_failed_count();
    let mount = Path::new("/reader");
    assert_eq!(state.count_failed_of(mount), Some(REASON));
    assert_eq!(state.counts_of(mount), None);
}

#[test]
fn a_new_count_and_a_new_device_end_the_failure_of_the_count() {
    let mount = Path::new("/reader");
    let mut state = state_with_a_failed_count();
    state.load_request(Some(LibraryId("main".to_owned())));
    assert_eq!(state.count_failed_of(mount), None);

    let mut state = state_with_a_failed_count();
    state.set_devices(vec![reader("kobo:2")]);
    assert_eq!(state.count_failed_of(mount), None);
}
