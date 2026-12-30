use super::*;
use ryn_api::fault::Fault;

fn copy_gone() -> ApiError {
    ApiError::invalid(text!("client-device-copy-gone"))
}

fn gone_in_german() -> ApiError {
    ApiError {
        message: "Der E-Reader wurde getrennt.".to_owned(),
        ..Fault::DeviceGone.error()
    }
}

fn not_previewed_in_german() -> ApiError {
    ApiError::new(ErrorKind::Forbidden, "Keine Vorschau.").marked(ErrorMark::SyncNotPreviewed)
}

#[test]
fn a_copy_that_the_other_mac_lost_is_no_e_reader_that_left() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("KOBOeReader");
    fs::create_dir(&mount).unwrap();

    let error = copy_gone_error(Fault::DeviceGone.error(), &mount, copy_gone);

    assert_eq!(error.message, text!("client-device-copy-gone"));
    assert_ne!(error.message, Fault::DeviceGone.message());
}

#[test]
fn an_e_reader_that_left_stays_an_e_reader_that_left() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("KOBOeReader");

    let error = copy_gone_error(Fault::DeviceGone.error(), &mount, copy_gone);

    assert_eq!(error.message, Fault::DeviceGone.message());
}

#[test]
fn another_error_of_the_server_stays() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("KOBOeReader");
    fs::create_dir(&mount).unwrap();

    let error = copy_gone_error(Fault::DiskFull.error(), &mount, copy_gone);

    assert_eq!(error.message, Fault::DiskFull.message());
}

#[test]
fn the_apply_of_a_preview_that_another_copy_replaced_is_out_of_date() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("KOBOeReader");
    fs::create_dir(&mount).unwrap();

    let replaced = applied_copy_error(not_previewed_in_german(), Some(&mount));
    let copy_lost = applied_copy_error(gone_in_german(), Some(&mount));
    let without_mount = applied_copy_error(Fault::DeviceGone.error(), None);

    assert_eq!(replaced.message, text!("core-sync-out-of-date"));
    assert_eq!(copy_lost.message, text!("core-sync-out-of-date"));
    assert_eq!(without_mount.message, Fault::DeviceGone.message());
}

#[test]
fn an_error_of_a_computer_in_another_language_shows_in_the_language_of_this_one() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("KOBOeReader");
    let left = copy_gone_error(gone_in_german(), &mount, copy_gone);
    fs::create_dir(&mount).unwrap();
    let copy_lost = copy_gone_error(gone_in_german(), &mount, copy_gone);

    assert_eq!(left.message, Fault::DeviceGone.message());
    assert_eq!(copy_lost.message, text!("client-device-copy-gone"));
}
