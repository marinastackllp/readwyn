//! A call of an e-reader through the other Mac whose copy on the other Mac is gone (a
//! second copy of the app on this Mac replaced it) says so, never "The e-reader was
//! disconnected" for an e-reader that is still there (`docs/storage.md`, "The client and
//! the server").

use super::*;
use ryn_api::fault::Fault;

fn copy_gone() -> ApiError {
    ApiError::invalid(text!("client-device-copy-gone"))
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
    let not_previewed = ApiError::invalid(ryn_api::system::of_this_device(
        text!("server-sync-not-previewed").to_owned(),
    ));

    let replaced = applied_copy_error(not_previewed, Some(&mount));
    let copy_lost = applied_copy_error(Fault::DeviceGone.error(), Some(&mount));
    let without_mount = applied_copy_error(Fault::DeviceGone.error(), None);

    assert_eq!(replaced.message, text!("core-sync-out-of-date"));
    assert_eq!(copy_lost.message, text!("core-sync-out-of-date"));
    assert_eq!(without_mount.message, Fault::DeviceGone.message());
}
