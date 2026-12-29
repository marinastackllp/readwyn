use super::*;
use ryn_protocol::keys::HybridKey;

const T: Timestamp = Timestamp(1_800_000_000_000);

fn at(ms: i64) -> Timestamp {
    Timestamp(T.0 + ms)
}

#[test]
fn sec_a_new_pairing_of_a_paired_id_does_not_inherit_its_access_request() {
    let dir = tempfile::tempdir().unwrap();
    let mut macs = Macs::load(&dir.path().join("macs.json")).unwrap();
    let pair = |macs: &mut Macs, now| {
        let (code, _) = macs.new_code(Level::Guest, now);
        let key = HybridKey::generate();
        let paired = super::tests::pair_from(macs, &code, &key, "b", "192.168.1.31", now);
        assert_eq!(paired, Ok(Level::Guest));
        key
    };
    for denied in [false, true] {
        let earlier = pair(&mut macs, at(0));
        macs.ask_access("b", Level::Admin, at(1)).unwrap();
        if denied {
            macs.answer_access("b", false, at(2)).unwrap();
        }

        let later = pair(&mut macs, at(3));

        assert_eq!(macs.access_request_count(at(4)), 0, "denied: {denied}");
        let standing = macs.standing("b", at(4)).unwrap();
        assert_eq!(standing.asked_for, None, "denied: {denied}");
        assert_eq!(standing.denied, None, "denied: {denied}");
        assert!(macs.answer_access("b", true, at(5)).is_err());
        let level = |key: &HybridKey| {
            let signature = key.sign(&keys::login_message(&[1; 32], "server", "b"));
            macs.verify("b", &[1; 32], "server", &signature)
        };
        assert_eq!(level(&later), Some(Level::Guest), "denied: {denied}");
        assert_eq!(level(&earlier), None, "denied: {denied}");
    }
}
