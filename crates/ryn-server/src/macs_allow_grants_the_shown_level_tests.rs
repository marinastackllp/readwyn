use super::*;
use ryn_api::ErrorKind;
use ryn_protocol::keys::HybridKey;

const T: Timestamp = Timestamp(1_800_000_000_000);

fn at(ms: i64) -> Timestamp {
    Timestamp(T.0 + ms)
}

fn scratch(name: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "ryn-hardening-{}-{}-{}",
        std::process::id(),
        name,
        nanos
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn sec_allow_of_a_shown_access_request_does_not_grant_a_later_higher_level() {
    let dir = scratch("sec_s51_1");
    let mut macs = Macs::load(&dir.join("macs.json")).unwrap();

    let (code, _) = macs.new_code(Level::Guest, T);
    let key = HybridKey::generate();
    super::tests::pair_from(&mut macs, &code, &key, "b", "192.168.1.31", at(1)).unwrap();
    assert_eq!(macs.level("b"), Some(Level::Guest));

    // The Mac asks for Read. The owner sees this request (the notification shows it).
    macs.ask_access("b", Level::Reading, at(2)).unwrap();
    let shown = macs.list(at(2)).access_requests;
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].level, Level::Reading);
    let shown = shown[0].clone();

    // In the same millisecond, the Mac asks for Admin. The request replaces the first.
    macs.ask_access("b", Level::Admin, at(2)).unwrap();
    let pending = macs.list(at(2)).access_requests;
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].level, Level::Admin);

    // The owner clicks Allow on the notification for Read: the answer carries the level
    // and the `at` of the shown request. The server refuses it.
    let error = macs
        .answer_access_shown("b", true, shown.level, shown.at, at(3))
        .expect_err("the answer to the replaced request was refused");
    assert_eq!(error.kind, ErrorKind::Invalid);
    assert_eq!(
        macs.level("b"),
        Some(Level::Guest),
        "Allow of the request for Read gave a level"
    );
    assert_eq!(macs.list(at(3)).access_requests.len(), 1);
}
