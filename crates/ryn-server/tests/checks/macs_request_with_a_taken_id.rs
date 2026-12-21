use ryn_api::{Level, Timestamp};
use ryn_protocol::keys::{HybridKey, login_message};
use ryn_server::macs::{Asked, Macs};

const T: Timestamp = Timestamp(1_800_000_000_000);

fn at(ms: i64) -> Timestamp {
    Timestamp(T.0 + ms)
}

#[test]
fn sec_a_request_with_a_taken_mac_id_does_not_get_the_pairing() {
    let dir = tempfile::tempdir().unwrap();
    let mut macs = Macs::load(&dir.path().join("macs.json")).unwrap();

    // The owner's Mac A asks to pair. The notification shows its name; it carries only
    // the Mac ID.
    let real = HybridKey::generate();
    assert_eq!(
        macs.ask(
            "mac-x",
            "Sid's MacBook Air",
            "192.168.1.31",
            &real.public(),
            "418203",
            T,
        ),
        Asked::Waits
    );

    // A device on the network asks with the same Mac ID and name, from another address
    // and with its own key.
    let attacker = HybridKey::generate();
    assert_eq!(
        macs.ask(
            "mac-x",
            "Sid's MacBook Air",
            "192.168.1.66",
            &attacker.public(),
            "993710",
            at(500),
        ),
        Asked::Taken
    );
    assert_eq!(macs.list(at(600)).requests[0].number, "418203");

    let _ = macs.answer("mac-x", true, Level::Reading, at(1_000));

    // The key of the other device must not prove the Mac ID.
    let forged = attacker.sign(&login_message(&[1; 32], "server", "mac-x"));
    assert_eq!(
        macs.verify("mac-x", &[1; 32], "server", &forged),
        None,
        "Allow of the owner's request paired the key of another device that re-asked \
         with the same Mac ID"
    );
}
