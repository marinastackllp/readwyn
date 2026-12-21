use super::*;

#[test]
fn a_seat_file_without_a_kind_is_a_linux_seat() {
    // The seat files before the Windows seats.
    let seat = parse(br#"{"vm": "readwyn-stranger-r1-a", "out": "/r/a"}"#).unwrap();
    assert_eq!(
        seat,
        SeatFile {
            kind: Kind::Linux,
            vm: "readwyn-stranger-r1-a".into(),
            remote: None,
            out: PathBuf::from("/r/a"),
            holder: None,
            freed: false,
        }
    );
}

#[test]
fn a_windows_seat_names_its_vm_its_remote_and_its_record() {
    let seat = parse(
        br#"{"kind": "windows", "vm": "readwyn-win-1", "remote": "remote-a", "out": "/r/w"}"#,
    )
    .unwrap();
    assert_eq!(seat.kind, Kind::Windows);
    assert_eq!(seat.vm, "readwyn-win-1");
    assert_eq!(seat.remote.as_deref(), Some("remote-a"));
    assert_eq!(seat.out, PathBuf::from("/r/w"));
    assert!(!seat.freed);
}

#[test]
fn a_freed_seat_says_so() {
    let seat = parse(br#"{"vm": "v", "out": "/r", "freed": true}"#).unwrap();
    assert!(seat.freed);
}

#[test]
fn a_seat_of_another_kind_or_without_a_vm_or_a_record_is_refused() {
    assert!(parse(br#"{"kind": "macos", "vm": "v", "out": "/r"}"#).is_err());
    assert!(parse(br#"{"kind": 1, "vm": "v", "out": "/r"}"#).is_err());
    assert!(parse(br#"{"out": "/r"}"#).is_err());
    assert!(parse(br#"{"vm": "", "out": "/r"}"#).is_err());
    assert!(parse(br#"{"vm": "v"}"#).is_err());
    assert!(parse(b"not json").is_err());
}

#[test]
fn the_json_of_a_seat_reads_back_as_the_same_seat() {
    for seat in [
        SeatFile {
            kind: Kind::Linux,
            vm: "readwyn-stranger-a".into(),
            remote: Some("remote-a".into()),
            out: PathBuf::from("/r/a"),
            holder: Some("seat-2".into()),
            freed: false,
        },
        SeatFile {
            kind: Kind::Windows,
            vm: "readwyn-win-2".into(),
            remote: None,
            out: PathBuf::from("/r/w"),
            holder: None,
            freed: true,
        },
    ] {
        let text = seat.to_json().to_string();
        assert_eq!(parse(text.as_bytes()).unwrap(), seat, "{text}");
    }
    let linux = SeatFile {
        kind: Kind::Linux,
        vm: "v".into(),
        remote: None,
        out: PathBuf::from("/r"),
        holder: None,
        freed: false,
    };
    assert_eq!(linux.to_json()["kind"], "linux");
    assert!(linux.to_json().get("holder").is_none());
}

#[test]
fn a_linux_seat_of_the_pool_names_the_holder_of_its_lease() {
    // `strangers seat` takes a slot of the pool `readwyn-strangers` through a holder of
    // its own (docs/platforms/vm-linux.md, "The pool and the holders"); `strangers free`
    // releases that lease.
    let seat = parse(
        br#"{"kind": "linux", "vm": "readwyn-stranger-3", "remote": "remote-a", "out": "/r/a", "holder": "seat-2"}"#,
    )
    .unwrap();
    assert_eq!(seat.vm, "readwyn-stranger-3");
    assert_eq!(seat.holder.as_deref(), Some("seat-2"));
    assert_eq!(seat.to_json()["holder"], "seat-2");
    // A seat file before the pool, and a Windows seat, name no holder.
    let old = parse(br#"{"vm": "readwyn-stranger-r1-a", "out": "/r/a"}"#).unwrap();
    assert_eq!(old.holder, None);
    let empty = parse(br#"{"vm": "v", "out": "/r", "holder": ""}"#).unwrap();
    assert_eq!(empty.holder, None);
}
