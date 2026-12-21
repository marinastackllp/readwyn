use super::*;

#[test]
fn a_version_is_three_numbers() {
    assert_eq!(Version::parse("0.2.0"), Some(Version(0, 2, 0)));
    assert_eq!(Version::parse("10.0.12"), Some(Version(10, 0, 12)));
    for bad in [
        "0.2",
        "0.2.0.1",
        "v0.2.0",
        "0.2.0-beta",
        "",
        "0..1",
        "a.b.c",
        "0.+2.0",
    ] {
        assert_eq!(Version::parse(bad), None, "{bad}");
    }
}

#[test]
fn versions_compare_by_number_not_by_text() {
    assert!(is_newer("0.2.0", "0.1.0"));
    assert!(is_newer("0.10.0", "0.9.0"));
    assert!(is_newer("1.0.0", "0.99.99"));
    assert!(is_newer("0.1.1", "0.1.0"));
    assert!(!is_newer("0.1.0", "0.1.0"));
    assert!(!is_newer("0.1.0", "0.2.0"));
    // A text that is not a version says nothing.
    assert!(!is_newer("0.2", "0.1.0"));
    assert!(!is_newer("0.2.0", ""));
}

#[test]
fn the_card_says_what_is_out_and_what_stays() {
    let app = UpdateNotice {
        kind: UpdateKind::App,
        version: "0.2.0".into(),
        current: "0.1.0".into(),
        download: "https://readwyn.com/download".into(),
        server_name: None,
    };
    assert_eq!(app.title(), "Readwyn 0.2.0 is out");
    assert_eq!(
        app.line(),
        "You have 0.1.0. Your libraries and settings stay."
    );
    let server = UpdateNotice {
        kind: UpdateKind::Server,
        server_name: Some("Sid’s NAS".into()),
        ..app
    };
    assert_eq!(server.title(), "Readwyn server 0.2.0 is out");
    assert_eq!(
        server.line(),
        "Sid’s NAS has 0.1.0. Install the new package there; its libraries stay."
    );
}
