use std::sync::Mutex;

use ryn_api::calls::PartialBackend;
use ryn_api::{ApiResult, ConnectedMacs, Level, PairedMac, Timestamp};
use serde_json::Value;

struct Server(Mutex<Vec<PairedMac>>);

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
        Server(Mutex::new(vec![
            mac("in-use", "MacBook Pro", true),
            mac("lost", "MacBook Pro", false),
            mac("desk", "Desk", false),
        ]))
    }

    fn paired(&self) -> Vec<(String, Level)> {
        let macs = self.0.lock().unwrap();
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
            macs: self.0.lock().unwrap().clone(),
            ..ConnectedMacs::default()
        })
    }

    fn set_mac_level(&self, id: &str, level: Level) -> ApiResult<()> {
        let mut macs = self.0.lock().unwrap();
        macs.iter_mut()
            .filter(|m| m.id == id)
            .for_each(|m| m.level = level);
        Ok(())
    }

    fn remove_mac(&self, id: &str) -> ApiResult<()> {
        self.0.lock().unwrap().retain(|m| m.id != id);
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
