use std::io;

use super::*;
use ryn_convert::{ConvertError, SourceKind};

#[test]
fn a_classifier_that_panics_fails_the_file_only() {
    let classify = |_: &[u8]| -> Result<SourceKind, ConvertError> {
        panic!("a classifier panic on a bad file")
    };
    match convert_bytes(b"not a book", classify) {
        Ok(Outcome::Failed(reason)) => assert_eq!(reason, ConversionFailure::ConverterFailed),
        _ => panic!("a panic of the classifier must fail the file"),
    }
}

#[test]
fn an_epub_3_needs_no_conversion() {
    let classify = |_: &[u8]| -> Result<SourceKind, ConvertError> { Ok(SourceKind::Epub3) };
    assert!(matches!(
        convert_bytes(b"an EPUB 3", classify),
        Ok(Outcome::NotNeeded)
    ));
}

#[test]
fn a_damaged_file_is_damaged_and_other_failures_fail() {
    let corrupt = |_: &[u8]| -> Result<SourceKind, ConvertError> {
        Err(ConvertError::Corrupt("a phrase refers to itself".into()))
    };
    assert!(matches!(
        convert_bytes(b"a book", corrupt),
        Ok(Outcome::Damaged(ConversionFailure::Damaged))
    ));
    let drm = |_: &[u8]| -> Result<SourceKind, ConvertError> { Err(ConvertError::Drm) };
    assert!(matches!(
        convert_bytes(b"a book", drm),
        Ok(Outcome::Failed(ConversionFailure::Drm))
    ));
}

#[test]
fn a_converter_that_cannot_start_is_a_fault_of_the_computer() {
    for kind in [io::ErrorKind::WouldBlock, io::ErrorKind::OutOfMemory] {
        let refused =
            |_: &[u8]| -> Result<SourceKind, ConvertError> { Err(io::Error::from(kind).into()) };
        let error = convert_bytes(b"a book", refused)
            .err()
            .expect("the caller records nothing");
        assert_eq!(error.message, Fault::LowMemory.message());
    }
}

#[test]
fn drm_of_an_epub_names_the_message_of_the_health_check() {
    assert_eq!(
        epub_error_message(&ConvertError::Drm),
        ryn_text::text!("core-health-drm")
    );
    let corrupt = ConvertError::Corrupt("a phrase refers to itself".into());
    assert!(epub_error_message(&corrupt).contains("a phrase refers to itself"));
}
