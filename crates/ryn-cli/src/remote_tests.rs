use std::sync::Mutex;

use ryn_api::calls::PartialBackend;
use ryn_api::{
    AccessRequest, ApiError, ApiResult, ConnectedMacs, GuestSees, Level, PairRequest, PairedMac,
    ServerStatus, Timestamp,
};
use serde_json::Value;

#[derive(Default)]
struct Server {
    macs: Mutex<Vec<PairedMac>>,
    requests: Vec<PairRequest>,
    access_requests: Vec<AccessRequest>,
    answers: Mutex<Vec<(String, Timestamp, bool, Level)>>,
    guests_see: Mutex<GuestSees>,
}

impl Server {
    fn new() -> Server {
        let mac = |id: &str, name: &str, connected| PairedMac {
            id: id.into(),
            name: name.into(),
            level: Level::Reading,
            connected,
            last_connected: Some(Timestamp(1_000)),
            paired_at: Timestamp(0),
        };
        Server {
            macs: Mutex::new(vec![
                mac("in-use", "MacBook Pro", true),
                mac("lost", "MacBook Pro", false),
                mac("desk", "Desk", false),
            ]),
            ..Server::default()
        }
    }

    fn asks_to_pair(mut self, id: &str, number: &str) -> Server {
        self.requests.push(PairRequest {
            id: id.into(),
            name: "Tablet".into(),
            address: "192.168.1.31".into(),
            number: number.into(),
            at: Timestamp(7),
        });
        self
    }

    fn asks_for(mut self, id: &str, level: Level) -> Server {
        self.access_requests.push(AccessRequest {
            id: id.into(),
            name: "Desk".into(),
            current: Level::Reading,
            level,
            at: Timestamp(9),
        });
        self
    }

    fn answers(&self) -> Vec<(String, Timestamp, bool, Level)> {
        self.answers.lock().unwrap().clone()
    }

    fn refused(&self, args: &[&str]) -> String {
        let (code, error) = self.run(args);
        assert_eq!(self.answers(), [], "{args:?}");
        assert_eq!(code, 2, "{args:?}: {error}");
        error["error"]["message"].as_str().unwrap().to_owned()
    }

    fn paired(&self) -> Vec<(String, Level)> {
        let macs = self.macs.lock().unwrap();
        macs.iter().map(|m| (m.id.clone(), m.level)).collect()
    }

    fn run(&self, args: &[&str]) -> (i32, Value) {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = crate::run(self, &crate::Env::default(), &args, &mut out, &mut err);
        (code, serde_json::from_slice(&err).unwrap_or(Value::Null))
    }
}

impl PartialBackend for Server {
    fn connected_macs(&self) -> ApiResult<ConnectedMacs> {
        Ok(ConnectedMacs {
            macs: self.macs.lock().unwrap().clone(),
            requests: self.requests.clone(),
            access_requests: self.access_requests.clone(),
            ..ConnectedMacs::default()
        })
    }

    fn answer_request(&self, id: &str, at: Timestamp, allow: bool, level: Level) -> ApiResult<()> {
        let mut answers = self.answers.lock().unwrap();
        answers.push((id.into(), at, allow, level));
        Ok(())
    }

    fn answer_access_request(
        &self,
        id: &str,
        allow: bool,
        level: Level,
        at: Timestamp,
    ) -> ApiResult<()> {
        let asked = self.access_requests.iter().find(|r| r.id == id).unwrap();
        if asked.level != level {
            return Err(ApiError::invalid("The request changed."));
        }
        let mut answers = self.answers.lock().unwrap();
        answers.push((id.into(), at, allow, level));
        Ok(())
    }

    fn set_mac_level(&self, id: &str, level: Level) -> ApiResult<()> {
        let mut macs = self.macs.lock().unwrap();
        macs.iter_mut()
            .filter(|m| m.id == id)
            .for_each(|m| m.level = level);
        Ok(())
    }

    fn server_status(&self) -> ApiResult<ServerStatus> {
        Ok(ServerStatus {
            guest_sees: *self.guests_see.lock().unwrap(),
            ..ServerStatus::default()
        })
    }

    fn set_guest_sees(&self, sees: GuestSees) -> ApiResult<()> {
        *self.guests_see.lock().unwrap() = sees;
        Ok(())
    }

    fn remove_mac(&self, id: &str) -> ApiResult<()> {
        self.macs.lock().unwrap().retain(|m| m.id != id);
        Ok(())
    }
}

#[test]
fn a_name_of_two_computers_changes_neither_and_the_error_lists_their_ids() {
    let server = Server::new();
    let before = server.paired();
    for args in [
        &["computer", "remove", "macbook pro", "--yes"][..],
        &["computer", "level", "MacBook Pro", "admin"],
    ] {
        let (code, error) = server.run(args);
        assert_eq!(server.paired(), before, "{args:?}");
        assert_eq!(code, 2, "{args:?}");
        let message = error["error"]["message"].as_str().unwrap();
        for part in ["in-use", "lost", "connected now", "1970-01-01T00:00:01"] {
            assert!(message.contains(part), "{part}: {message}");
        }
        assert!(!message.contains("desk"), "{message}");
    }
}

#[test]
fn an_id_or_the_name_of_one_computer_names_it() {
    let server = Server::new();
    assert_eq!(server.run(&["computer", "remove", "lost", "--yes"]).0, 0);
    assert_eq!(server.run(&["computer", "level", "desk", "guest"]).0, 0);
    assert_eq!(
        server.run(&["computer", "level", "macbook pro", "admin"]).0,
        0
    );
    assert_eq!(
        server.paired(),
        [
            ("in-use".into(), Level::Admin),
            ("desk".into(), Level::Guest)
        ]
    );
}

#[test]
fn sec_allow_of_a_paired_computer_needs_the_level_that_the_request_asks_for() {
    let server = Server::new().asks_for("desk", Level::Admin);
    let message = server.refused(&["computer", "allow", "desk"]);
    assert!(message.contains("--level"), "{message}");
    let message = server.refused(&["computer", "allow", "desk", "--number", "731054"]);
    assert!(message.contains("--level admin"), "{message}");
    let (code, answer) = server.run(&["computer", "allow", "desk", "--level", "admin"]);
    assert_eq!(code, 0, "{answer}");
    assert_eq!(
        server.answers(),
        [("desk".into(), Timestamp(9), true, Level::Admin)]
    );
}

#[test]
fn sec_allow_of_a_new_computer_needs_the_number_that_both_show() {
    let server = Server::new().asks_to_pair("tablet", "731054");
    for args in [
        &["computer", "allow", "tablet"][..],
        &["computer", "allow", "tablet", "--level", "reading"],
        &["computer", "allow", "tablet", "--number", "731055"],
        &["computer", "allow", "tablet", "--number", ""],
    ] {
        let message = server.refused(args);
        assert!(message.contains("number"), "{args:?}: {message}");
        assert!(!message.contains("731"), "{args:?}: {message}");
    }
    for (number, level) in [("731054", None), ("731 054", Some("guest"))] {
        let server = Server::new().asks_to_pair("tablet", "731054");
        let mut args = vec!["computer", "allow", "tablet", "--number", number];
        args.extend(level.iter().flat_map(|level| ["--level", level]));
        let (code, answer) = server.run(&args);
        assert_eq!(code, 0, "{answer}");
        let given = if level.is_some() {
            Level::Guest
        } else {
            Level::Reading
        };
        assert_eq!(
            server.answers(),
            [("tablet".into(), Timestamp(7), true, given)]
        );
    }
}

#[test]
fn sec_the_number_or_the_level_chooses_between_two_requests_of_one_computer() {
    let both = || {
        let server = Server::new().asks_to_pair("desk", "731054");
        server.asks_for("desk", Level::Admin)
    };
    let server = both();
    server.run(&["computer", "allow", "desk", "--level", "admin"]);
    assert_eq!(
        server.answers(),
        [("desk".into(), Timestamp(9), true, Level::Admin)]
    );
    let server = both();
    server.run(&["computer", "allow", "desk", "--number", "731054"]);
    assert_eq!(
        server.answers(),
        [("desk".into(), Timestamp(7), true, Level::Reading)]
    );
}

#[test]
fn allow_with_another_level_says_which_level_the_computer_asks_for() {
    let server = Server::new().asks_for("desk", Level::Admin);
    let message = server.refused(&["computer", "allow", "desk", "--level", "reading"]);
    assert!(message.contains("asks for the level admin"), "{message}");
    assert!(message.contains("computer level desk reading"), "{message}");
}

#[test]
fn guests_changes_only_the_values_that_the_options_name() {
    let server = Server::new();
    let none = GuestSees::default();
    assert_eq!(server.run(&["guests"]).0, 0);
    assert_eq!(*server.guests_see.lock().unwrap(), none);
    for (args, expected) in [
        (
            &["guests", "--status", "on", "--rating", "on"][..],
            GuestSees {
                status: true,
                rating: true,
                ..none
            },
        ),
        (
            &["guests", "--status", "off"],
            GuestSees {
                rating: true,
                ..none
            },
        ),
    ] {
        assert_eq!(server.run(args).0, 0, "{args:?}");
        assert_eq!(*server.guests_see.lock().unwrap(), expected, "{args:?}");
    }
    assert_eq!(server.run(&["guests", "--status", "maybe"]).0, 2);
}
