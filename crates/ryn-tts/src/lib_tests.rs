use super::*;

#[test]
fn a_finished_message_keeps_its_words() {
    // The core passes the message of a voice that did not load: it already says what
    // went wrong, and it must not get a second "The voice could not speak:".
    let message = TtsError::Engine("ONNX Runtime does not start".into()).to_string();
    assert_eq!(TtsError::Message(message.clone()).to_string(), message);
}

/// The player bar shows the message of an error of an engine. The words of ONNX Runtime,
/// of a phonemizer, or of a file system are for developers: they stay in the error, and
/// the message for the user does not show them.
#[test]
fn the_message_of_an_engine_error_has_no_words_of_the_engine() {
    let detail = "Non-zero status code returned while running Conv node. Name:'/conv1'";
    for error in [
        TtsError::Engine(detail.into()),
        TtsError::Phonemes(detail.into()),
        TtsError::Missing(detail.into()),
    ] {
        let message = error.to_string();
        assert!(!message.contains("Conv"), "{message}");
        assert!(!message.is_empty());
        assert!(format!("{error:?}").contains("Conv"));
    }
}
