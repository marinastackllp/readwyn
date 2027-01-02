use super::*;
use crate::reader::highlights::{colour_not_saved_text, not_deleted_text};
use crate::reader::place::{place_not_saved, setting_not_saved};
use crate::reader::unsaved::note_not_saved_text;
use ryn_api::ErrorKind;
use ryn_api::fault::Fault;
use ryn_text::text;

struct FontStays(ApiError);

impl ryn_api::PartialBackend for FontStays {
    fn remove_reader_font(&self, _: u64, _: Option<&[PathBuf]>) -> ApiResult<()> {
        Err(self.0.clone())
    }
}

fn font_messages(reason: &str) -> [String; 2] {
    font_messages_of(ApiError::new(ErrorKind::Io, reason))
}

fn font_messages_of(error: ApiError) -> [String; 2] {
    let backend = FontStays(error);
    [
        remove_font(&backend, 1).unwrap_err().message,
        forget_font(&backend, 1, &[]).unwrap_err().message,
    ]
}

fn faults() -> Vec<String> {
    Fault::ALL.into_iter().map(Fault::message).collect()
}

/// The list in the comment of `reader-highlight-colour-not-saved`.
fn reasons_of_a_library() -> Vec<String> {
    let name = "Desk";
    let address = "desk.local:7000";
    vec![
        text!("core-book-gone").to_owned(),
        text!("core-library-newer").to_owned(),
        text!("core-library-damaged").to_owned(),
        text!("core-library-unread", name = name),
        text!("core-library-unread-nameless").to_owned(),
        text!("core-libraries-moving").to_owned(),
        text!("core-call-not-run").to_owned(),
        text!("core-secret-store-failed").to_owned(),
        text!("client-other-mac-unreachable").to_owned(),
        text!("client-bad-answer", name = name),
        text!("client-cant-reach-address", address = address),
        text!("client-not-readwyn", address = address),
        text!("client-did-not-allow-this-mac", name = name),
        text!("client-removed-this-mac", name = name),
        text!("client-not-the-paired", name = name),
        text!("client-waiting-to-allow", name = name),
        text!("client-needs-to-know", name = name),
        text!(
            "server-level-too-low",
            level = "Guest",
            name = name,
            needed = "Read"
        ),
        text!("server-removed-this-mac", name = name),
        text!("server-stopped-sharing", name = name),
        text!("server-call-unknown", name = name),
    ]
}

fn times_it_says_the_failure(message: &str) -> usize {
    let verbs = ["save", "store", "keep", "delete", "remove"];
    let could_not = verbs.map(|verb| format!("could not {verb}"));
    let phrases = could_not.iter().map(String::as_str);
    phrases
        .chain(["was not", "were not"])
        .map(|phrase| message.matches(phrase).count())
        .sum()
}

#[test]
fn a_font_that_stays_says_so_once() {
    let own = text!("core-font-not-removed");
    let complete = ApiError::other(own).marked(ryn_api::ErrorMark::SaysWhatFailed);
    assert_eq!(font_messages_of(complete), [own, own]);
    let unreadable = text!("core-font-unreadable").to_owned();
    for reason in faults().into_iter().chain([unreadable]) {
        let message = format!("The font was not removed. {reason}");
        assert_eq!(font_messages(&reason), [message.clone(), message]);
    }
}

#[test]
fn an_error_that_says_what_failed_gets_no_second_sentence() {
    for own in [
        text!("client-server-did-not-start"),
        text!("core-download-cannot-start"),
    ] {
        let complete = ApiError::other(own).marked(ryn_api::ErrorMark::SaysWhatFailed);
        assert_eq!(setting_not_saved(complete).message, own);
    }
}

#[test]
fn a_change_that_is_not_stored_says_so_once_with_each_reason() {
    for reason in faults().into_iter().chain(reasons_of_a_library()) {
        let error = ApiError::other(reason.clone());
        let messages = [
            colour_not_saved_text(&error),
            not_deleted_text(&error),
            note_not_saved_text(&reason),
            place_not_saved(error.clone()).message,
            setting_not_saved(error).message,
        ];
        for message in messages.iter().chain(&font_messages(&reason)) {
            assert_eq!(times_it_says_the_failure(message), 1, "{message}");
            assert!(message.ends_with(&format!(". {reason}")), "{message}");
            assert!(reason.ends_with('.'), "a whole sentence: {reason}");
        }
    }
}
