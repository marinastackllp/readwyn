use parking_lot::Mutex;
use ryn_api::{
    ApiResult, Connection, LinkState, PartialBackend, PendingChanges, Target, Timestamp,
};

use super::{CardSection, card_sections};
use crate::state::ViewState;

const NAME: &str = "Sid’s iMac";

fn another_mac(state: LinkState) -> Connection {
    Connection {
        target: Target::AnotherMac {
            address: "host:1".to_owned(),
        },
        state,
        ..Connection::this_mac(NAME)
    }
}

struct OtherMac {
    link: Mutex<LinkState>,
    words: Mutex<u32>,
}

impl OtherMac {
    fn set(&self, link: LinkState, words: u32) {
        *self.link.lock() = link;
        *self.words.lock() = words;
    }
}

impl PartialBackend for OtherMac {
    fn connection(&self) -> ApiResult<Connection> {
        Ok(another_mac(self.link.lock().clone()))
    }

    fn check_connection(&self) -> ApiResult<Connection> {
        Ok(another_mac(self.link.lock().clone()))
    }

    fn pending_changes(&self) -> ApiResult<PendingChanges> {
        Ok(PendingChanges {
            words: *self.words.lock(),
            ..PendingChanges::default()
        })
    }
}

fn look_at_jobs(state: &mut ViewState, backend: &OtherMac) {
    let found = crate::import::actions::poll_jobs(backend, state.jobs_request());
    state.apply_jobs_found(found, false);
}

fn look_at_server(state: &mut ViewState, backend: &OtherMac) {
    let poll = crate::server::actions::poll_server(backend, state.poll_request(15, 2));
    state.apply_poll(poll, false, Timestamp(0));
}

fn with_five_waiting_changes() -> (ViewState, OtherMac) {
    let mut state = ViewState::default();
    state.server.connection = another_mac(LinkState::Unreachable);
    let backend = OtherMac {
        link: Mutex::new(LinkState::Unreachable),
        words: Mutex::new(5),
    };
    look_at_jobs(&mut state, &backend);
    assert!(matches!(
        &card_sections(&state)[0],
        CardSection::Waiting { .. }
    ));
    (state, backend)
}

#[test]
fn the_card_counts_the_changes_while_the_check_of_the_connection_sends_them() {
    let (mut state, backend) = with_five_waiting_changes();
    backend.set(LinkState::Connected, 3);

    look_at_jobs(&mut state, &backend);

    assert_eq!(
        card_sections(&state)[0],
        CardSection::Sending {
            title: "Sending to Sid’s iMac".into(),
            line: "2 of 5 changes from offline".into(),
        }
    );
}

#[test]
fn the_card_says_no_change_when_the_check_of_the_connection_sent_them_all() {
    let (mut state, backend) = with_five_waiting_changes();
    backend.set(LinkState::Connected, 0);

    look_at_server(&mut state, &backend);

    assert_eq!(state.server.connection.state, LinkState::Connected);
    let sections = card_sections(&state);
    assert!(
        !sections.iter().any(|section| matches!(
            section,
            CardSection::Sending { .. } | CardSection::Waiting { .. }
        )),
        "{sections:?}"
    );
}
