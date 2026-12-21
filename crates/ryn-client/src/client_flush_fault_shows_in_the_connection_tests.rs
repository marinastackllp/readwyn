//! A fault of this computer that stops the flush of the queue of changes shows in the
//! message of the connection, and a flush that works removes it (`docs/storage.md`, "The
//! client and the server").

use super::*;
use ryn_api::fault::Fault;

#[test]
fn a_fault_of_the_queue_file_is_the_message() {
    let result: ApiResult<()> = Err(Fault::DiskFull.error());

    assert_eq!(
        flush_message(None, &result),
        Some(Fault::DiskFull.message())
    );
}

#[test]
fn a_flush_that_works_removes_the_message_of_a_fault() {
    assert_eq!(
        flush_message(Some(Fault::NoAccess.message()), &Ok(())),
        None
    );
}

#[test]
fn a_network_error_keeps_the_message_of_the_connection() {
    let lost = Fault::NetworkLost.message();
    let result: ApiResult<()> = Err(ApiError::new(
        ErrorKind::Network,
        text!("client-other-mac-unreachable"),
    ));

    assert_eq!(flush_message(Some(lost.clone()), &result), Some(lost));
}

#[test]
fn a_flush_that_works_keeps_another_message() {
    let other = "The code is not right.".to_owned();

    assert_eq!(flush_message(Some(other.clone()), &Ok(())), Some(other));
}

/// A change of a newer version of the app stops the flush: its message shows in the
/// connection until a flush works.
#[test]
fn a_change_of_a_newer_version_is_the_message_until_a_flush_works() {
    let newer = text!("client-queue-newer").to_owned();
    let result: ApiResult<()> = Err(ApiError::other(newer.clone()));

    assert_eq!(flush_message(None, &result), Some(newer.clone()));
    assert_eq!(flush_message(Some(newer), &Ok(())), None);
}
