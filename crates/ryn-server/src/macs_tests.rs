use super::*;
use ryn_api::ErrorKind;
use ryn_protocol::keys::HybridKey;

const T: Timestamp = Timestamp(1_800_000_000_000);
const B: &str = "192.168.1.31";

fn at(ms: i64) -> Timestamp {
    Timestamp(T.0 + ms)
}

fn macs() -> (tempfile::TempDir, Macs) {
    let dir = tempfile::tempdir().unwrap();
    let macs = Macs::load(&dir.path().join("macs.json")).unwrap();
    (dir, macs)
}

pub(super) fn pair_from(
    macs: &mut Macs,
    code: &str,
    key: &HybridKey,
    id: &str,
    address: &str,
    now: Timestamp,
) -> Result<Level, PairError> {
    let open = macs.code_for(address, now)?;
    if open != code {
        macs.wrong_code(address, &open, now);
        return Err(PairError::WrongCode);
    }
    macs.pair_with_code(id, "Mac B", &key.public(), address, &open, now)
}

fn pair(
    macs: &mut Macs,
    code: &str,
    key: &HybridKey,
    id: &str,
    now: Timestamp,
) -> Result<Level, PairError> {
    pair_from(macs, code, key, id, B, now)
}

fn wrong(code: &str) -> &'static str {
    if code == "000000" { "000001" } else { "000000" }
}

fn login(key: &HybridKey, n: u8, id: &str) -> Signature {
    key.sign(&keys::login_message(&[n; 32], "server", id))
}

#[test]
fn a_code_pairs_one_mac_once() {
    let (_dir, mut macs) = macs();
    let (code, _) = macs.new_code(Level::Reading, T);
    let key = HybridKey::generate();
    assert_eq!(macs.status("b", T), MacStatus::Unknown);
    assert_eq!(pair(&mut macs, &code, &key, "b", at(1)), Ok(Level::Reading));
    assert_eq!(macs.status("b", at(2)), MacStatus::Paired);
    assert_eq!(macs.get("b").unwrap().public_key, key.public());
    let other = HybridKey::generate();
    assert_eq!(
        pair(&mut macs, &code, &other, "c", at(3)),
        Err(PairError::NoCode)
    );
}

#[test]
fn a_wrong_or_expired_code_does_not_pair() {
    let (_dir, mut macs) = macs();
    let (code, _) = macs.new_code(Level::Reading, T);
    let key = HybridKey::generate();
    assert_eq!(
        pair(&mut macs, wrong(&code), &key, "b", at(1)),
        Err(PairError::WrongCode)
    );
    assert_eq!(
        pair(&mut macs, &code, &key, "b", at(CODE_LIFETIME_MS + 1)),
        Err(PairError::NoCode)
    );
}

#[test]
fn a_new_code_replaces_the_open_code() {
    let (_dir, mut macs) = macs();
    let (first, _) = macs.new_code(Level::Reading, T);
    let (second, _) = macs.new_code(Level::Guest, at(1));
    assert_ne!(first, second);
    let key = HybridKey::generate();
    assert_eq!(
        pair(&mut macs, &first, &key, "b", at(2)),
        Err(PairError::WrongCode)
    );
    assert_eq!(pair(&mut macs, &second, &key, "b", at(3)), Ok(Level::Guest));
}

#[test]
fn five_wrong_codes_of_one_address_block_that_address_until_a_new_code() {
    let (_dir, mut macs) = macs();
    let (code, _) = macs.new_code(Level::Reading, T);
    let key = HybridKey::generate();
    for _ in 0..MAX_WRONG_CODES_PER_ADDRESS {
        assert_eq!(
            pair_from(&mut macs, wrong(&code), &key, "x", "10.0.0.66", at(1)),
            Err(PairError::WrongCode)
        );
    }
    assert_eq!(
        pair_from(&mut macs, &code, &key, "x", "10.0.0.66", at(2)),
        Err(PairError::Blocked)
    );
    assert!(!macs.codes_closed());
    assert_eq!(pair(&mut macs, &code, &key, "b", at(3)), Ok(Level::Reading));
    let (code, _) = macs.new_code(Level::Reading, at(4));
    assert_eq!(
        pair_from(&mut macs, &code, &key, "x", "10.0.0.66", at(5)),
        Ok(Level::Reading)
    );
}

#[test]
fn fifty_wrong_codes_in_all_close_the_code_until_the_owner_makes_a_new_one() {
    let (_dir, mut macs) = macs();
    let (code, _) = macs.new_code(Level::Reading, T);
    let key = HybridKey::generate();
    let mut n = 0;
    'outer: for a in 0..20 {
        for _ in 0..MAX_WRONG_CODES_PER_ADDRESS - 1 {
            let address = format!("10.0.1.{a}");
            assert_eq!(
                pair_from(&mut macs, wrong(&code), &key, "x", &address, at(1)),
                Err(PairError::WrongCode),
                "wrong code {n}"
            );
            n += 1;
            if n == MAX_WRONG_CODES {
                break 'outer;
            }
        }
    }
    assert!(macs.codes_closed());
    assert_eq!(
        macs.list(at(2)).code_message(),
        Some(ryn_api::server::too_many_wrong_codes())
    );
    assert_eq!(
        pair(&mut macs, &code, &key, "b", at(2)),
        Err(PairError::NoCode)
    );
    let (code, _) = macs.new_code(Level::Reading, at(3));
    assert!(!macs.codes_closed());
    assert_eq!(macs.list(at(3)).code_message(), None);
    assert_eq!(pair(&mut macs, &code, &key, "b", at(4)), Ok(Level::Reading));
}

#[test]
fn a_wrong_proof_of_a_code_that_closed_counts_for_nothing() {
    let (_dir, mut macs) = macs();
    let (old, _) = macs.new_code(Level::Reading, T);
    let (code, _) = macs.new_code(Level::Reading, at(1));
    for _ in 0..MAX_WRONG_CODES_PER_ADDRESS {
        macs.wrong_code(B, &old, at(2));
    }
    let key = HybridKey::generate();
    assert_eq!(pair(&mut macs, &code, &key, "b", at(3)), Ok(Level::Reading));
}

#[test]
fn a_paired_mac_proves_its_key_at_each_connection() {
    let (_dir, mut macs) = macs();
    let (code, _) = macs.new_code(Level::Admin, T);
    let key = HybridKey::generate();
    pair(&mut macs, &code, &key, "b", at(1)).unwrap();
    let signature = login(&key, 2, "b");
    assert_eq!(
        macs.verify("b", &[2; 32], "server", &signature),
        Some(Level::Admin)
    );
    assert_eq!(macs.verify("b", &[3; 32], "server", &signature), None);
    let stranger = HybridKey::generate();
    assert_eq!(
        macs.verify("b", &[2; 32], "server", &login(&stranger, 2, "b")),
        None
    );
    let half = Signature {
        mldsa65: login(&stranger, 2, "b").mldsa65,
        ..signature.clone()
    };
    assert_eq!(macs.verify("b", &[2; 32], "server", &half), None);
}

#[test]
fn a_request_waits_for_allow_or_deny() {
    let (_dir, mut macs) = macs();
    let key = HybridKey::generate();
    assert_eq!(
        macs.ask("b", "Mac B", B, &key.public(), "042917", T),
        Asked::Waits
    );
    assert_eq!(macs.status("b", at(1)), MacStatus::Waiting);
    let listed = macs.list(at(1)).requests;
    assert_eq!(listed[0].name, "Mac B");
    assert_eq!(listed[0].number, "042917");
    macs.answer("b", true, Level::Reading, at(2)).unwrap();
    assert_eq!(macs.status("b", at(3)), MacStatus::Paired);
    assert_eq!(macs.level("b"), Some(Level::Reading));
    assert!(macs.list(at(3)).requests.is_empty());

    macs.ask(
        "c",
        "Mac C",
        "192.168.1.32",
        &HybridKey::generate().public(),
        "000001",
        at(4),
    );
    macs.answer("c", false, Level::Reading, at(5)).unwrap();
    assert_eq!(macs.status("c", at(6)), MacStatus::Denied);
    assert!(macs.answer("c", true, Level::Reading, at(7)).is_err());
}

#[test]
fn a_request_with_another_key_does_not_replace_a_waiting_request() {
    let (_dir, mut macs) = macs();
    let real = HybridKey::generate();
    assert_eq!(
        macs.ask("b", "Mac B", B, &real.public(), "111111", T),
        Asked::Waits
    );
    let attacker = HybridKey::generate();
    assert_eq!(
        macs.ask(
            "b",
            "Mac B",
            "192.168.1.66",
            &attacker.public(),
            "222222",
            at(1)
        ),
        Asked::Taken
    );
    let listed = macs.list(at(2)).requests;
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].number, "111111");
    assert_eq!(listed[0].address, B);
    assert_eq!(
        macs.ask("b", "Mac B", B, &real.public(), "333333", at(3)),
        Asked::Waits
    );
    assert_eq!(macs.list(at(4)).requests[0].number, "333333");
    macs.answer("b", true, Level::Reading, at(5)).unwrap();
    assert_eq!(macs.get("b").unwrap().public_key, real.public());
}

#[test]
fn requests_to_pair_are_limited() {
    let (_dir, mut macs) = macs();
    let key = HybridKey::generate().public();
    for i in 0..10 {
        macs.ask(&format!("x{i}"), "X", "192.168.1.66", &key, "1", at(i));
    }
    assert_eq!(macs.request_count(at(20)), MAX_REQUESTS_PER_ADDRESS as u32);
    assert_eq!(macs.status("x9", at(20)), MacStatus::Waiting);
    assert_eq!(macs.status("x0", at(20)), MacStatus::Unknown);
    for i in 0..2 * MAX_REQUESTS {
        macs.ask(
            &format!("y{i}"),
            "Y",
            &format!("10.0.{i}.1"),
            &key,
            "1",
            at(30),
        );
    }
    assert_eq!(macs.request_count(at(40)), MAX_REQUESTS as u32);
    assert_eq!(macs.status("x9", at(40)), MacStatus::Waiting);
    let last = format!("y{}", 2 * MAX_REQUESTS - 1);
    assert_eq!(macs.status(&last, at(40)), MacStatus::Unknown);
    assert_eq!(
        macs.ask("x9", "X", "192.168.1.66", &key, "1", at(41)),
        Asked::Waits
    );
    assert_eq!(macs.status("x9", at(42)), MacStatus::Waiting);
    assert_eq!(macs.request_count(at(42)), MAX_REQUESTS as u32);
    let later = at(REQUEST_LIFETIME_MS + 100);
    macs.ask(&last, "Y", "10.0.99.1", &key, "1", later);
    assert_eq!(macs.status(&last, later), MacStatus::Waiting);
}

#[test]
fn a_request_of_a_full_address_replaces_its_oldest_one_also_if_every_place_is_taken() {
    let (_dir, mut macs) = macs();
    let key = HybridKey::generate().public();
    let mut ask = |id: &str, address: &str, ms| macs.ask(id, "X", address, &key, "1", at(ms));
    for i in 0..MAX_REQUESTS_PER_ADDRESS {
        assert_eq!(ask(&format!("x{i}"), "10.0.0.1", 0), Asked::Waits);
    }
    for i in MAX_REQUESTS_PER_ADDRESS..MAX_REQUESTS {
        let address = format!("10.0.1.{i}");
        assert_eq!(ask(&format!("y{i}"), &address, 1), Asked::Waits);
    }
    assert_eq!(ask("new", "10.0.0.1", 2), Asked::Waits);
    assert_eq!(macs.status("new", at(3)), MacStatus::Waiting);
    assert_eq!(macs.status("x0", at(3)), MacStatus::Unknown);
    assert_eq!(macs.status("x1", at(3)), MacStatus::Waiting);
    assert_eq!(macs.request_count(at(3)), MAX_REQUESTS as u32);
}

#[test]
fn the_last_place_is_for_an_address_without_a_request() {
    let (_dir, mut macs) = macs();
    let key = HybridKey::generate().public();
    for i in 0..MAX_REQUESTS - 1 {
        let address = format!("10.0.0.{}", i / MAX_REQUESTS_PER_ADDRESS);
        assert_eq!(
            macs.ask(&format!("a{i}"), "A", &address, &key, "1", T),
            Asked::Waits
        );
    }
    assert_eq!(macs.request_count(T), (MAX_REQUESTS - 1) as u32);
    let busy = format!("10.0.0.{}", (MAX_REQUESTS - 2) / MAX_REQUESTS_PER_ADDRESS);
    assert_eq!(macs.ask("z", "Z", &busy, &key, "1", T), Asked::Full);
    assert_eq!(
        macs.ask("b", "Mac B", "192.168.7.7", &key, "1", T),
        Asked::Waits
    );
    assert_eq!(macs.request_count(T), MAX_REQUESTS as u32);
    assert_eq!(
        macs.ask("c", "Mac C", "192.168.7.8", &key, "1", T),
        Asked::Full
    );
}

#[test]
fn a_removed_mac_must_pair_again() {
    let (_dir, mut macs) = macs();
    let (code, _) = macs.new_code(Level::Reading, T);
    let key = HybridKey::generate();
    pair(&mut macs, &code, &key, "b", at(1)).unwrap();
    macs.remove("b").unwrap();
    assert_eq!(macs.status("b", at(2)), MacStatus::Removed);
    assert_eq!(
        macs.verify("b", &[1; 32], "server", &login(&key, 1, "b")),
        None
    );
    let (code, _) = macs.new_code(Level::Guest, at(3));
    assert_eq!(pair(&mut macs, &code, &key, "b", at(4)), Ok(Level::Guest));
    assert_eq!(macs.status("b", at(5)), MacStatus::Paired);
}

fn paired(level: Level) -> (tempfile::TempDir, Macs) {
    let (dir, mut macs) = macs();
    let (code, _) = macs.new_code(level, T);
    pair(&mut macs, &code, &HybridKey::generate(), "b", at(1)).unwrap();
    (dir, macs)
}

#[test]
fn a_paired_mac_asks_for_a_higher_level_and_the_owner_allows_it() {
    let (_dir, mut macs) = paired(Level::Guest);
    assert_eq!(
        macs.ask_access("b", Level::Guest, at(2)).unwrap_err().kind,
        ErrorKind::Invalid,
        "only a higher level"
    );
    assert_eq!(
        macs.ask_access("c", Level::Reading, at(2))
            .unwrap_err()
            .kind,
        ErrorKind::NotFound,
        "only a paired Mac"
    );
    macs.ask_access("b", Level::Reading, at(2)).unwrap();
    assert_eq!(macs.access_request_count(at(3)), 1);
    assert_eq!(
        macs.list(at(3)).access_requests,
        [AccessRequest {
            id: "b".into(),
            name: "Mac B".into(),
            current: Level::Guest,
            level: Level::Reading,
            at: at(2),
        }]
    );
    assert_eq!(
        macs.standing("b", at(3)),
        Some(Standing {
            level: Level::Guest,
            asked_for: Some(Level::Reading),
            denied: None,
            guest_sees: Default::default(),
        })
    );
    macs.answer_access("b", true, at(4)).unwrap();
    assert_eq!(macs.level("b"), Some(Level::Reading));
    assert_eq!(
        macs.standing("b", at(5)),
        Some(Standing {
            level: Level::Reading,
            asked_for: None,
            denied: None,
            guest_sees: Default::default(),
        })
    );
    assert_eq!(
        macs.answer_access("b", true, at(6)).unwrap_err().kind,
        ErrorKind::NotFound
    );
    assert_eq!(macs.standing("c", at(6)), None);
}

#[test]
fn a_denied_access_request_shows_until_the_next_request() {
    let (_dir, mut macs) = paired(Level::Reading);
    macs.ask_access("b", Level::Admin, at(2)).unwrap();
    macs.answer_access("b", false, at(3)).unwrap();
    assert_eq!(macs.level("b"), Some(Level::Reading));
    assert_eq!(macs.access_request_count(at(4)), 0);
    assert_eq!(
        macs.standing("b", at(4)).unwrap().denied,
        Some(Level::Admin)
    );
    macs.ask_access("b", Level::Admin, at(5)).unwrap();
    let standing = macs.standing("b", at(6)).unwrap();
    assert_eq!(standing.denied, None);
    assert_eq!(standing.asked_for, Some(Level::Admin));
}

#[test]
fn a_new_level_or_a_removal_ends_the_access_request() {
    let (_dir, mut macs) = paired(Level::Guest);
    macs.ask_access("b", Level::Reading, at(2)).unwrap();
    macs.ask_access("b", Level::Admin, at(3)).unwrap();
    assert_eq!(macs.list(at(4)).access_requests.len(), 1);
    macs.set_level("b", Level::Admin).unwrap();
    assert_eq!(macs.access_request_count(at(5)), 0);
    macs.set_level("b", Level::Guest).unwrap();
    macs.ask_access("b", Level::Reading, at(6)).unwrap();
    macs.remove("b").unwrap();
    assert_eq!(macs.access_request_count(at(7)), 0);
}

#[test]
fn an_access_request_waits_for_a_day() {
    let (_dir, mut macs) = paired(Level::Guest);
    macs.ask_access("b", Level::Reading, at(2)).unwrap();
    assert_eq!(macs.access_request_count(at(REQUEST_LIFETIME_MS)), 1);
    assert_eq!(macs.access_request_count(at(REQUEST_LIFETIME_MS + 2)), 0);
}

#[test]
fn the_paired_macs_survive_a_restart() {
    let (dir, mut macs) = macs();
    let (code, _) = macs.new_code(Level::Reading, T);
    let key = HybridKey::generate();
    pair(&mut macs, &code, &key, "b", at(1)).unwrap();
    macs.set_level("b", Level::Admin).unwrap();
    macs.connected("b", at(2));
    assert_eq!(macs.connected_count(), 1);
    drop(macs);
    let mut again = Macs::load(&dir.path().join("macs.json")).unwrap();
    assert_eq!(again.level("b"), Some(Level::Admin));
    let verify = |macs: &Macs, key| macs.verify("b", &[1; 32], "server", &login(key, 1, "b"));
    assert_eq!(verify(&again, &key), Some(Level::Admin));
    assert_eq!(verify(&again, &HybridKey::generate()), None);
    let listed = again.list(at(3));
    assert_eq!(listed.macs[0].last_connected, Some(at(2)));
    assert!(!listed.macs[0].connected);
    assert_eq!(again.connected_count(), 0);
}

#[test]
fn an_answer_to_a_shown_request_answers_only_that_request() {
    let (_dir, mut macs) = macs();
    let real = HybridKey::generate();
    assert_eq!(
        macs.ask("b", "Mac B", B, &real.public(), "1", T),
        Asked::Waits
    );
    let shown = macs.list(T).requests[0].at;
    let other = real.clone();
    assert_eq!(
        macs.ask("b", "Mac B", "192.168.1.66", &other.public(), "2", T),
        Asked::Waits
    );
    let pending = macs.list(T).requests[0].at;
    assert_ne!(pending, shown);
    assert_eq!(
        macs.answer_shown("b", shown, true, Level::Reading, at(1))
            .unwrap_err()
            .kind,
        ErrorKind::Invalid
    );
    assert_eq!(macs.level("b"), None);
    assert_eq!(macs.status("b", at(1)), MacStatus::Waiting);
    assert_eq!(
        macs.answer_shown("b", shown, false, Level::Reading, at(1))
            .unwrap_err()
            .kind,
        ErrorKind::Invalid
    );
    assert_eq!(macs.status("b", at(1)), MacStatus::Waiting);
    macs.answer_shown("b", pending, true, Level::Reading, at(2))
        .unwrap();
    assert_eq!(macs.level("b"), Some(Level::Reading));
    assert_eq!(
        macs.verify("b", &[1; 32], "server", &login(&other, 1, "b")),
        Some(Level::Reading)
    );
    assert_eq!(
        macs.answer_shown("b", pending, true, Level::Reading, at(3))
            .unwrap_err()
            .kind,
        ErrorKind::NotFound
    );
}

#[test]
fn an_answer_to_a_shown_access_request_gives_only_the_shown_level() {
    let (_dir, mut macs) = paired(Level::Guest);
    macs.ask_access("b", Level::Reading, at(2)).unwrap();
    let shown = macs.list(at(2)).access_requests[0].clone();
    assert_eq!(shown.level, Level::Reading);
    macs.ask_access("b", Level::Admin, at(2)).unwrap();
    let pending = macs.list(at(2)).access_requests[0].clone();
    assert_eq!(pending.level, Level::Admin);
    assert_ne!(pending.at, shown.at);
    assert_eq!(
        macs.answer_access_shown("b", true, Level::Reading, shown.at, at(3))
            .unwrap_err()
            .kind,
        ErrorKind::Invalid
    );
    assert_eq!(macs.level("b"), Some(Level::Guest));
    assert_eq!(
        macs.answer_access_shown("b", true, Level::Reading, pending.at, at(3))
            .unwrap_err()
            .kind,
        ErrorKind::Invalid
    );
    assert_eq!(macs.level("b"), Some(Level::Guest));
    assert_eq!(macs.access_request_count(at(3)), 1);
    macs.answer_access_shown("b", true, Level::Admin, pending.at, at(4))
        .unwrap();
    assert_eq!(macs.level("b"), Some(Level::Admin));
    assert_eq!(macs.access_request_count(at(5)), 0);
}

#[test]
fn a_request_after_one_that_left_in_the_same_millisecond_gets_another_at() {
    let (_dir, mut macs) = macs();
    let key = HybridKey::generate().public();
    assert_eq!(
        macs.ask("b", "Mac B", "192.168.1.31", &key, "1", T),
        Asked::Waits
    );
    let shown = macs.list(T).requests[0].at;
    macs.answer("b", false, Level::Reading, T).unwrap();
    assert_eq!(
        macs.ask("b", "Mac B", "192.168.1.31", &key, "1", T),
        Asked::Waits
    );
    let pending = macs.list(T).requests[0].at;
    assert_ne!(pending, shown);
    assert_eq!(
        macs.answer_shown("b", shown, true, Level::Reading, T)
            .unwrap_err()
            .kind,
        ErrorKind::Invalid
    );
    assert_eq!(macs.level("b"), None);
    assert_eq!(
        macs.ask("c", "Mac C", "10.0.0.1", &key, "1", T),
        Asked::Waits
    );
    let first = macs
        .list(T)
        .requests
        .into_iter()
        .find(|r| r.id == "c")
        .unwrap()
        .at;
    for i in 0..MAX_REQUESTS_PER_ADDRESS {
        assert_eq!(
            macs.ask(&format!("x{i}"), "X", "10.0.0.1", &key, "1", T),
            Asked::Waits
        );
    }
    assert_eq!(macs.status("c", T), MacStatus::Unknown);
    assert_eq!(
        macs.ask("c", "Mac C", "10.0.0.2", &key, "1", T),
        Asked::Waits
    );
    let again = macs
        .list(T)
        .requests
        .into_iter()
        .find(|r| r.id == "c")
        .unwrap()
        .at;
    assert_ne!(again, first);
    assert_eq!(
        macs.answer_shown("c", first, true, Level::Reading, T)
            .unwrap_err()
            .kind,
        ErrorKind::Invalid
    );
    assert_eq!(macs.status("c", T), MacStatus::Waiting);
    assert_eq!(
        macs.ask("d", "Mac D", "10.0.0.3", &key, "1", at(5)),
        Asked::Waits
    );
    let d = macs
        .list(at(5))
        .requests
        .into_iter()
        .find(|r| r.id == "d")
        .unwrap()
        .at;
    assert_eq!(d, at(5));
    assert_eq!(macs.request_ats.len(), 1);
}

#[test]
fn an_access_request_after_a_denied_one_in_the_same_millisecond_gets_another_at() {
    let (_dir, mut macs) = paired(Level::Guest);
    macs.ask_access("b", Level::Reading, at(2)).unwrap();
    let shown = macs.list(at(2)).access_requests[0].clone();
    macs.answer_access("b", false, at(2)).unwrap();
    macs.ask_access("b", Level::Reading, at(2)).unwrap();
    let pending = macs.list(at(2)).access_requests[0].clone();
    assert_eq!(pending.level, shown.level);
    assert_ne!(pending.at, shown.at);
    assert_eq!(
        macs.answer_access_shown("b", true, Level::Reading, shown.at, at(2))
            .unwrap_err()
            .kind,
        ErrorKind::Invalid
    );
    assert_eq!(macs.level("b"), Some(Level::Guest));
    assert_eq!(macs.access_request_count(at(2)), 1);
}

#[test]
fn sec_after_the_libraries_go_to_another_process_no_change_reaches_the_file() {
    let (dir, mut macs) = paired(Level::Guest);
    macs.ask_access("b", Level::Reading, at(2)).unwrap();
    let asked = macs.list(at(2)).access_requests[0].at;
    let (code, _) = macs.new_code(Level::Reading, at(2));
    let path = dir.path().join("macs.json");
    macs.close();
    let of_the_other_process = br#"{"macs": [], "of": "the other process"}"#;
    fs::write(&path, of_the_other_process).unwrap();

    let key = HybridKey::generate();
    assert!(pair(&mut macs, &code, &key, "c", at(3)).is_err());
    assert!(macs.set_level("b", Level::Admin).is_err());
    assert!(
        macs.answer_access_shown("b", true, Level::Reading, asked, at(3))
            .is_err()
    );
    assert!(macs.remove("b").is_err());
    assert!(macs.reset(at(4)).is_err());
    macs.connected("b", at(5));
    macs.disconnected("b", at(6));
    assert_eq!(fs::read(&path).unwrap(), of_the_other_process);
}
