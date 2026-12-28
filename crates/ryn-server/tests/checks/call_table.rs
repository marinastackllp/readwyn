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
    assert!(table.lines().count() >= 123);
}
