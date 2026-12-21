use ryn_api::{UpdateKind, UpdateNotice};

use crate::state::ViewState;

fn notice(kind: UpdateKind, version: &str) -> UpdateNotice {
    UpdateNotice {
        kind,
        version: version.to_owned(),
        current: "0.1.0".to_owned(),
        download: "https://readwyn.com/download".to_owned(),
        server_name: None,
    }
}

#[test]
fn new_notices_replace_the_notices_that_show() {
    let mut state = ViewState {
        updates: vec![notice(UpdateKind::App, "0.2.0")],
        ..ViewState::default()
    };
    state.apply_updates(vec![notice(UpdateKind::Server, "0.3.0")]);
    assert_eq!(state.updates, vec![notice(UpdateKind::Server, "0.3.0")]);
}

#[test]
fn later_takes_the_first_notice_and_leaves_the_next() {
    let mut state = ViewState {
        updates: vec![
            notice(UpdateKind::App, "0.2.0"),
            notice(UpdateKind::Server, "0.3.0"),
        ],
        ..ViewState::default()
    };
    assert_eq!(
        state.take_update_notice(),
        Some(notice(UpdateKind::App, "0.2.0"))
    );
    assert_eq!(
        state.update_notice(),
        Some(&notice(UpdateKind::Server, "0.3.0"))
    );
}

#[test]
fn later_without_a_notice_takes_nothing() {
    assert_eq!(ViewState::default().take_update_notice(), None);
}
