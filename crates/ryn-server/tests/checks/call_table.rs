//! A change of a line of `call_table.txt` is a change of the protocol
//! (`docs/information/server.md`, "A change of the protocol").

use ryn_protocol::wire::Call;

#[test]
fn every_call_keeps_its_wire_form_and_its_level() {
    let table = include_str!("../call_table.txt");
    for line in table.lines() {
        let mut parts = line.splitn(3, ' ');
        let (level, local, json) = (
            parts.next().unwrap(),
            parts.next().unwrap(),
            parts.next().unwrap(),
        );
        let call: Call = serde_json::from_str(json).unwrap();
        assert_eq!(serde_json::to_string(&call).unwrap(), json);
        assert_eq!(format!("{:?}", call.level()), level, "{json}");
        assert_eq!(call.local_only().to_string(), local, "{json}");
    }
    let error = serde_json::from_str::<Call>(r#"{"call":""}"#).unwrap_err();
    let error = error.to_string();
    let (_, calls) = error.split_once("expected one of ").unwrap();
    let calls: Vec<&str> = calls.split('`').skip(1).step_by(2).collect();
    assert!(calls.contains(&"ping"), "{calls:?}");
    for call in calls {
        let start = format!(r#"{{"call":"{call}""#);
        assert!(table.contains(&start), "no line has the call {call}");
    }
}
