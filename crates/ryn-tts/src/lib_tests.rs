use super::*;

#[test]
fn a_finished_message_keeps_its_words() {
    let message = TtsError::Engine("ONNX Runtime does not start".into()).to_string();
    assert_eq!(TtsError::Message(message.clone()).to_string(), message);
}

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
