use super::*;
use ryn_api::fault::Fault;
use ryn_protocol::keys::HybridKey;

const T: Timestamp = Timestamp(1_800_000_000_000);
const B: &str = "192.168.1.31";

fn at(ms: i64) -> Timestamp {
    Timestamp(T.0 + ms)
}

#[test]
fn a_mac_that_pairs_with_a_code_is_connected_at_its_pairing() {
    let dir = tempfile::tempdir().unwrap();
    let mut macs = Macs::load(&dir.path().join("macs.json")).unwrap();
    let (code, _) = macs.new_code(Level::Reading, T);
    let key = HybridKey::generate();
    let open = macs.code_for(B, at(1)).unwrap();
    assert_eq!(
        macs.pair_with_code("b", "Mac B", &key.public(), B, &open, at(1)),
        Ok(Level::Reading)
    );
    assert_eq!(open, code);
    // The file holds the whole pairing: a fault before the first connection is noted
    // loses nothing.
    let again = Macs::load(&dir.path().join("macs.json")).unwrap();
    assert_eq!(again.get("b").unwrap().last_connected, Some(at(1)));
}

#[test]
fn a_mac_that_the_owner_allows_is_connected_at_its_request() {
    let dir = tempfile::tempdir().unwrap();
    let mut macs = Macs::load(&dir.path().join("macs.json")).unwrap();
    let key = HybridKey::generate();
    assert_eq!(
        macs.ask("b", "Mac B", B, &key.public(), "123456", at(1)),
        Asked::Waits
    );
    macs.answer("b", true, Level::Reading, at(5)).unwrap();
    let again = Macs::load(&dir.path().join("macs.json")).unwrap();
    let record = again.get("b").unwrap();
    assert_eq!(record.paired_at, at(5));
    assert!(record.last_connected.is_some_and(|t| t <= at(5)));
}

#[test]
fn a_pairing_that_the_file_cannot_keep_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    // The app folder is gone: the server never makes it again.
    let folder = dir.path().join("readwyn");
    let mut macs = Macs::load(&folder.join("macs.json")).unwrap();
    let (code, _) = macs.new_code(Level::Reading, T);
    let key = HybridKey::generate();
    let open = macs.code_for(B, at(1)).unwrap();
    assert_eq!(
        macs.pair_with_code("b", "Mac B", &key.public(), B, &open, at(1)),
        Err(PairError::Save(Fault::FolderGone.message()))
    );
    assert!(macs.get("b").is_none());
    assert!(!folder.exists());
    // The folder is back: the same code pairs.
    fs::create_dir_all(&folder).unwrap();
    let open = macs.code_for(B, at(2)).unwrap();
    assert_eq!(open, code);
    assert_eq!(
        macs.pair_with_code("b", "Mac B", &key.public(), B, &open, at(2)),
        Ok(Level::Reading)
    );
}

#[test]
fn an_answer_that_the_file_cannot_keep_leaves_the_request_waiting() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("readwyn");
    let mut macs = Macs::load(&folder.join("macs.json")).unwrap();
    let key = HybridKey::generate();
    macs.ask("b", "Mac B", B, &key.public(), "123456", at(1));
    let error = macs.answer("b", true, Level::Reading, at(2)).unwrap_err();
    assert_eq!(error.message, Fault::FolderGone.message());
    assert!(macs.get("b").is_none());
    assert_eq!(macs.request_count(at(3)), 1);
}

#[test]
fn a_removal_that_the_file_cannot_keep_leaves_the_mac_paired() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("readwyn");
    fs::create_dir_all(&folder).unwrap();
    let mut macs = Macs::load(&folder.join("macs.json")).unwrap();
    let key = HybridKey::generate();
    macs.ask("b", "Mac B", B, &key.public(), "123456", at(1));
    macs.answer("b", true, Level::Reading, at(2)).unwrap();
    // The folder goes away: a disk that left.
    let moved = dir.path().join("moved");
    fs::rename(&folder, &moved).unwrap();
    assert!(macs.remove("b").is_err());
    assert!(macs.set_level("b", Level::Admin).is_err());
    assert_eq!(macs.level("b"), Some(Level::Reading));
    assert!(!folder.exists());
}
