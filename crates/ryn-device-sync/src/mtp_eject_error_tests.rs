use super::*;

#[test]
fn an_eject_during_a_write_says_that_readwyn_still_writes() {
    let error = eject_error(MtpError::Busy, Maker::Kindle);
    assert_eq!(
        error.message,
        "Readwyn is still writing to the device. Try again when the sync ends."
    );
}
