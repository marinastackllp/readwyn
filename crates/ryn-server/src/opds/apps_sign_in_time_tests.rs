use super::*;

fn checks() -> u32 {
    CHECKS.with(std::cell::Cell::get)
}

#[test]
fn sec_an_unknown_user_runs_the_same_check_as_a_wrong_password() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = ReaderAppStore::load(&dir.path().join("reader-apps.json")).unwrap();
    let (app, password) = store.add("Boox", false, Timestamp(1)).unwrap();

    let before = checks();
    assert!(store.sign_in(&app.user, "wrong", Timestamp(2)).is_none());
    let wrong_password = checks() - before;
    assert_eq!(wrong_password, 1);

    let before = checks();
    assert!(store.sign_in("nobody", &password, Timestamp(3)).is_none());
    assert_eq!(
        checks() - before,
        wrong_password,
        "an unknown user name skipped the check of the password"
    );

    let empty_dir = tempfile::tempdir().unwrap();
    let mut empty = ReaderAppStore::load(&empty_dir.path().join("reader-apps.json")).unwrap();
    let before = checks();
    assert!(empty.sign_in("nobody", "wrong", Timestamp(4)).is_none());
    assert_eq!(checks() - before, wrong_password);
}
