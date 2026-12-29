use super::*;
use ryn_protocol::keys::HybridKey;

const T: Timestamp = Timestamp(1_800_000_000_000);
const B: &str = "192.168.1.66";

fn macs() -> (tempfile::TempDir, Macs) {
    let dir = tempfile::tempdir().unwrap();
    let macs = Macs::load(&dir.path().join("macs.json")).unwrap();
    (dir, macs)
}

#[test]
fn sec_runs_in_flight_of_one_address_count_against_its_wrong_codes() {
    let (_dir, mut macs) = macs();
    let (code, _) = macs.new_code(Level::Reading, T);
    for i in 0..MAX_WRONG_CODES_PER_ADDRESS {
        assert_eq!(macs.code_for(B, T), Ok(code.clone()), "run {i}");
    }
    assert_eq!(
        macs.code_for(B, T),
        Err(PairError::Blocked),
        "more runs at once than wrong codes of an address"
    );
    assert_eq!(macs.code_for("10.0.0.1", T), Ok(code.clone()));
    macs.release_code("10.0.0.1", &code, T);
    macs.release_code(B, &code, T);
    assert_eq!(macs.code_for(B, T), Ok(code.clone()));
    for _ in 0..MAX_WRONG_CODES_PER_ADDRESS {
        macs.wrong_code(B, &code, T);
    }
    assert_eq!(macs.code_for(B, T), Err(PairError::Blocked));
    let (earlier, _) = macs.new_code(Level::Reading, T);
    for _ in 0..MAX_WRONG_CODES_PER_ADDRESS {
        assert_eq!(macs.code_for(B, T), Ok(earlier.clone()));
    }

    let (code, _) = macs.new_code(Level::Reading, T);
    assert_eq!(macs.code_for(B, T), Ok(code.clone()));
    for _ in 0..MAX_WRONG_CODES_PER_ADDRESS {
        macs.wrong_code(B, &earlier, T);
        macs.release_code(B, &earlier, T);
    }
    for run in 1..MAX_WRONG_CODES_PER_ADDRESS {
        assert_eq!(macs.code_for(B, T), Ok(code.clone()), "run {run}");
    }
    assert_eq!(
        macs.code_for(B, T),
        Err(PairError::Blocked),
        "a run of the earlier code ended a run of the new one"
    );
}

#[test]
fn sec_runs_in_flight_of_all_addresses_count_against_the_wrong_codes_in_all() {
    let (_dir, mut macs) = macs();
    let (code, _) = macs.new_code(Level::Reading, T);
    let addresses = MAX_WRONG_CODES / MAX_WRONG_CODES_PER_ADDRESS;
    for a in 0..addresses {
        for _ in 0..MAX_WRONG_CODES_PER_ADDRESS {
            assert_eq!(macs.code_for(&format!("10.0.1.{a}"), T), Ok(code.clone()));
        }
    }
    assert_eq!(macs.code_for("192.168.1.31", T), Err(PairError::Blocked));
    macs.release_code("10.0.1.0", &code, T);
    assert_eq!(macs.code_for("192.168.1.31", T), Ok(code));
}

#[test]
fn sec_a_right_code_after_four_wrong_ones_still_pairs() {
    let (_dir, mut macs) = macs();
    let (code, _) = macs.new_code(Level::Reading, T);
    for _ in 0..MAX_WRONG_CODES_PER_ADDRESS - 1 {
        let open = macs.code_for(B, T).unwrap();
        macs.wrong_code(B, &open, T);
    }
    let open = macs.code_for(B, T).unwrap();
    let key = HybridKey::generate();
    assert_eq!(
        macs.pair_with_code("b", "Mac B", &key.public(), B, &open, T),
        Ok(Level::Reading)
    );
    assert_eq!(open, code);
}
