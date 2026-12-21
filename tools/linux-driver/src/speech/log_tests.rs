use super::*;

#[test]
fn a_line_of_speech_gives_its_text() {
    let line = "00:34:52.859216 - SPEECH OUTPUT: 'Screen reader on.' {'established': False, 'family': {'name': None}}";
    assert_eq!(text_of_line(line).as_deref(), Some("Screen reader on."));
}

/// Orca 46 writes the text between single quotes as it is: an apostrophe in the text is
/// not escaped, and the text ends at the quote before the voice.
#[test]
fn an_apostrophe_in_the_text_does_not_end_it() {
    let line = "11:53:15.066289 - SPEECH OUTPUT: 'The Keeper's Almanac 1 highlight push button.' {'established': False, 'family': {'name': None, 'gender': None}}";
    assert_eq!(
        text_of_line(line).as_deref(),
        Some("The Keeper's Almanac 1 highlight push button.")
    );
}

#[test]
fn a_text_has_its_characters_as_they_are() {
    let line = r"00:00:01.000000 - SPEECH OUTPUT: 'Type in “Search” \ here' {}";
    assert_eq!(
        text_of_line(line).as_deref(),
        Some("Type in \u{201c}Search\u{201d} \\ here")
    );
}

#[test]
fn a_line_without_a_voice_ends_at_its_last_quote() {
    let line = "00:00:01.000000 - SPEECH OUTPUT: 'Readwyn frame.'";
    assert_eq!(text_of_line(line).as_deref(), Some("Readwyn frame."));
}

#[test]
fn other_lines_and_empty_texts_are_no_speech() {
    let log = "00:00:01 - SPEECH: Speak 'x' acss: {}\n\
               00:00:02 - SPEECH OUTPUT: 'Library' {}\n\
               00:00:03 - SPEECH OUTPUT: ' ' {}\n\
               00:00:04 - SPEECH OUTPUT: 'Search, entry' {}\n";
    assert_eq!(texts(log), vec!["Library", "Search, entry"]);
}

#[test]
fn a_cut_line_is_no_speech() {
    assert_eq!(text_of_line("00:00:01 - SPEECH OUTPUT: 'half"), None);
}

/// Say All logs each piece of text that it speaks as a line `DEFAULT: SAY ALL:`, not as
/// `SPEECH OUTPUT:`: without these lines, Say All looks silent in the transcript.
#[test]
fn a_piece_of_say_all_is_speech() {
    let line = "00:44:23.711909 - DEFAULT: SAY ALL: <Atspi.Accessible object at 0x7ed2a75564c0 (AtspiAccessible at 0x2c9573f0)> 'The discussion of Mr. Collins's offer was now ' (200848-200894, current: 200848)";
    assert_eq!(
        text_of_line(line).as_deref(),
        Some("The discussion of Mr. Collins's offer was now ")
    );
}
