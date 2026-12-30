use std::io;

use ryn_api::fault::{Access, Fault};
use ryn_device::DeviceError;
use ryn_kindle::KindleError;
use ryn_kobo::KoboError;

use super::*;

fn unknown() -> DeviceError {
    DeviceError::Io {
        path: "/x/a.sqlite".into(),
        source: io::Error::other("the words of the system"),
        access: Access::Read,
    }
}

#[test]
fn an_unknown_error_of_an_e_reader_shows_no_path_and_no_words_of_the_system() {
    let kobo = || KoboError::from(unknown());
    for error in [
        device_error(unknown()),
        device_error(kobo()),
        device_error(KoboError::AfterCommit(Box::new(kobo()))),
        device_error(KindleError::from(unknown())),
    ] {
        assert_eq!(error.message, Fault::FileFailed.message());
    }
}
