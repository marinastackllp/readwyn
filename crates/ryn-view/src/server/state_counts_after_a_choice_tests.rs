use ryn_api::{DeviceInfo, DeviceOptions, KindleContentType, LibraryId};

use crate::state::ViewState;
use crate::sync::DeviceOptionsRequest;

const OLD: DeviceOptions = DeviceOptions {
    skip_finished_when_reopened: false,
    convert_to_kepub: true,
    merge: true,
    kindle_content_type: KindleContentType::Ebok,
};
const CHOSEN: DeviceOptions = DeviceOptions {
    merge: false,
    ..OLD
};

fn with_counts_for_old() -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("main".into()));
    state.sync.devices = vec![DeviceInfo {
        mount_point: "/e-reader".into(),
        ..DeviceInfo::default()
    }];
    assert!(state.apply_ereader_options(None, OLD).load_sync);
    assert!(!state.apply_ereader_options(None, OLD).load_sync);
    state
}

#[test]
fn the_counts_load_again_after_a_choice_that_showed_before_its_store() {
    let mut state = with_counts_for_old();
    state.sync.show_choice(&DeviceOptionsRequest {
        key: None,
        options: CHOSEN,
    });
    assert_eq!(state.sync.shown_options(), Some(CHOSEN));
    assert!(state.apply_ereader_options(None, CHOSEN).load_sync);
    assert!(!state.apply_ereader_options(None, CHOSEN).load_sync);
}

#[test]
fn the_counts_load_again_after_a_load_that_missed_a_choice() {
    let mut state = with_counts_for_old();
    state.sync.options_missed_a_choice();
    assert!(state.apply_ereader_options(None, OLD).load_sync);
}
