use super::*;
use ryn_protocol::keys::HybridKey;

const T: Timestamp = Timestamp(1_800_000_000_000);

fn at(ms: i64) -> Timestamp {
    Timestamp(T.0 + ms)
}

fn temp_macs(name: &str) -> (PathBuf, Macs) {
    let dir = std::env::temp_dir().join(format!("ryn-hardening-{}-{name}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("macs.json");
    // Overwrite an old file of an earlier run instead of deleting it.
    fs::write(&path, b"{}").unwrap();
    let macs = Macs::load(&path).unwrap();
    (dir, macs)
}

fn pair(
    macs: &mut Macs,
    code: &str,
    key: &HybridKey,
    id: &str,
    _name: &str,
    now: Timestamp,
) -> Result<Level, PairError> {
    super::tests::pair_from(macs, code, key, id, "192.168.1.31", now)
}

#[test]
fn sec_a_new_pairing_of_a_paired_id_does_not_inherit_its_access_request() {
    let (_dir, mut macs) = temp_macs("sec_s33_0");

    let (code, _) = macs.new_code(Level::Guest, T);
    let victim = HybridKey::generate();
    assert_eq!(
        pair(&mut macs, &code, &victim, "b", "Sid's MacBook", at(1)),
        Ok(Level::Guest)
    );
    macs.ask_access("b", Level::Admin, at(2)).unwrap();
    assert_eq!(macs.access_request_count(at(3)), 1);

    // A visitor gets a Guest code and pairs with its own key under B's (public) ID.
    let (guest_code, _) = macs.new_code(Level::Guest, at(4));
    let attacker = HybridKey::generate();
    let paired = pair(
        &mut macs,
        &guest_code,
        &attacker,
        "b",
        "Sid's MacBook",
        at(5),
    );

    if paired.is_ok() {
        // The new pairing chose its own level from its code. The access request of the
        // Mac that had this ID before must not carry over to the new key.
        assert_eq!(
            macs.access_request_count(at(6)),
            0,
            "the access request of the old key survives the new pairing"
        );
        assert_eq!(
            macs.standing("b", at(6)).map(|s| s.asked_for),
            Some(None),
            "the new key inherits the pending request for Admin"
        );
        // If the owner allows what the list shows, the key of the Guest code must not
        // get Admin.
        let _ = macs.answer_access("b", true, at(7));
        let message = keys::login_message(&[1; 32], "server", "b");
        let signature = attacker.sign(&message);
        assert_ne!(
            macs.verify("b", &[1; 32], "server", &signature),
            Some(Level::Admin),
            "a key paired with a Guest code got Admin through the old access request"
        );
    } else {
        // A refusal of a code pairing for a paired ID keeps B's key and request.
        let message = keys::login_message(&[1; 32], "server", "b");
        assert_eq!(
            macs.verify("b", &[1; 32], "server", &victim.sign(&message)),
            Some(Level::Guest)
        );
        assert_eq!(
            macs.verify("b", &[1; 32], "server", &attacker.sign(&message)),
            None
        );
    }
}
