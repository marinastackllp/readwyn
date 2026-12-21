use ryn_api::{Level, Timestamp};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::wire::MacStatus;
use ryn_server::macs::{Asked, Macs, PairError};

const T: Timestamp = Timestamp(1_800_000_000_000);
const MINUTE: i64 = 60 * 1000;
const DAY: i64 = 24 * 60 * MINUTE;

fn at(ms: i64) -> Timestamp {
    Timestamp(T.0 + ms)
}

fn macs() -> (tempfile::TempDir, Macs) {
    let dir = tempfile::tempdir().unwrap();
    let macs = Macs::load(&dir.path().join("macs.json")).unwrap();
    (dir, macs)
}

fn pair(
    macs: &mut Macs,
    code: &str,
    key: &HybridKey,
    id: &str,
    now: Timestamp,
) -> Result<Level, PairError> {
    // As the server does after CPace: a code that is not the open code is a wrong proof.
    let address = "192.168.1.31";
    let open = macs.code_for(address, now)?;
    if open != code {
        macs.wrong_code(address, &open, now);
        return Err(PairError::WrongCode);
    }
    macs.pair_with_code(id, &format!("Mac {id}"), &key.public(), address, &open, now)
}

fn pair_new(macs: &mut Macs, id: &str, level: Level, now: Timestamp) {
    let (code, _) = macs.new_code(level, now);
    assert_eq!(
        pair(macs, &code, &HybridKey::generate(), id, now),
        Ok(level),
        "pairing {id}"
    );
}

#[test]
fn mut_load_refuses_a_file_that_it_cannot_read() {
    // A folder is no `macs.json`: only a missing file is a server without paired Macs.
    let dir = tempfile::tempdir().unwrap();
    assert!(Macs::load(dir.path()).is_err());
}

#[test]
fn mut_a_code_works_for_ten_minutes() {
    let (_dir, mut macs) = macs();
    let (code, expires) = macs.new_code(Level::Reading, T);
    assert_eq!(expires, at(10 * MINUTE));
    let key = HybridKey::generate();
    assert_eq!(
        pair(&mut macs, &code, &key, "b", at(10 * MINUTE - 1)),
        Ok(Level::Reading)
    );
}

#[test]
fn mut_a_code_stops_at_its_expiry() {
    let (_dir, mut macs) = macs();
    let (code, expires) = macs.new_code(Level::Reading, T);
    let key = HybridKey::generate();
    assert_eq!(
        pair(&mut macs, &code, &key, "b", expires),
        Err(PairError::NoCode)
    );
}

#[test]
fn mut_a_request_to_pair_waits_for_one_day() {
    let (_dir, mut macs) = macs();
    let key = HybridKey::generate();
    assert_eq!(
        macs.ask("b", "Mac b", "192.168.1.31", &key.public(), "1", T),
        Asked::Waits
    );
    assert_eq!(macs.status("b", at(DAY - 1)), MacStatus::Waiting);
    assert_eq!(macs.status("b", at(DAY)), MacStatus::Unknown);
}

#[test]
fn mut_a_new_code_differs_and_replaces_the_open_code() {
    let (_dir, mut macs) = macs();
    let (first, _) = macs.new_code(Level::Guest, T);
    let (second, _) = macs.new_code(Level::Admin, at(1));
    assert_ne!(first, second);
    assert_eq!(
        pair(&mut macs, &first, &HybridKey::generate(), "b", at(2)),
        Err(PairError::WrongCode)
    );
    assert_eq!(
        pair(&mut macs, &second, &HybridKey::generate(), "c", at(3)),
        Ok(Level::Admin)
    );
}

#[test]
fn mut_removing_two_macs_marks_both_removed() {
    let (_dir, mut macs) = macs();
    pair_new(&mut macs, "b", Level::Reading, T);
    pair_new(&mut macs, "c", Level::Reading, at(1));
    macs.remove("b").unwrap();
    macs.remove("c").unwrap();
    assert_eq!(macs.status("b", at(2)), MacStatus::Removed);
    assert_eq!(macs.status("c", at(2)), MacStatus::Removed);
}

#[test]
fn mut_pairing_again_keeps_the_other_removed_macs() {
    let (_dir, mut macs) = macs();
    pair_new(&mut macs, "b", Level::Reading, T);
    pair_new(&mut macs, "c", Level::Reading, at(1));
    macs.remove("b").unwrap();
    macs.remove("c").unwrap();
    pair_new(&mut macs, "b", Level::Guest, at(2));
    assert_eq!(macs.status("b", at(3)), MacStatus::Paired);
    assert_eq!(macs.status("c", at(3)), MacStatus::Removed);
}

#[test]
fn mut_pairing_with_a_code_ends_only_the_request_of_that_mac() {
    let (_dir, mut macs) = macs();
    let key_b = HybridKey::generate();
    let key_c = HybridKey::generate();
    assert_eq!(
        macs.ask("b", "Mac b", "192.168.1.31", &key_b.public(), "1", T),
        Asked::Waits
    );
    assert_eq!(
        macs.ask("c", "Mac c", "192.168.1.32", &key_c.public(), "1", at(1)),
        Asked::Waits
    );
    let (code, _) = macs.new_code(Level::Reading, at(2));
    assert_eq!(
        pair(&mut macs, &code, &key_c, "c", at(3)),
        Ok(Level::Reading)
    );
    let ids: Vec<String> = macs
        .list(at(4))
        .requests
        .into_iter()
        .map(|r| r.id)
        .collect();
    assert_eq!(ids, ["b"]);
    assert_eq!(macs.status("b", at(5)), MacStatus::Waiting);
    assert_eq!(macs.status("c", at(5)), MacStatus::Paired);
}

#[test]
fn mut_a_mac_stays_connected_until_its_last_connection_closes() {
    let (_dir, mut macs) = macs();
    pair_new(&mut macs, "b", Level::Reading, T);
    assert!(!macs.is_connected("b"));
    macs.connected("b", at(2));
    assert!(macs.is_connected("b"));
    macs.connected("b", at(3));
    assert!(
        !macs.disconnected("b", at(4)),
        "one connection is still open"
    );
    assert!(macs.is_connected("b"));
    assert!(macs.disconnected("b", at(5)), "the last connection closed");
    assert!(!macs.is_connected("b"));
}

#[test]
fn mut_a_closed_connection_records_the_time_of_its_mac_only() {
    let (_dir, mut macs) = macs();
    pair_new(&mut macs, "b", Level::Reading, T);
    pair_new(&mut macs, "c", Level::Reading, at(1));
    macs.connected("b", at(2));
    macs.disconnected("b", at(5));
    let listed = macs.list(at(6));
    let last = |id: &str| {
        listed
            .macs
            .iter()
            .find(|m| m.id == id)
            .unwrap_or_else(|| panic!("{id} is listed"))
            .last_connected
    };
    assert_eq!(last("b"), Some(at(5)));
    // Mac C keeps the time of the connection that paired it.
    assert_eq!(last("c"), Some(at(1)));
}
