use ryn_api::{ApiError, ErrorMark};

/// `text` gives the sentence that says what was not done, and the reason after it. The mark goes on
/// the error, so an outer sentence for the whole step does not go before this one.
pub fn not_done(text: impl FnOnce(&str) -> String) -> impl FnOnce(ApiError) -> ApiError {
    |error| {
        if error.mark == Some(ErrorMark::SaysWhatFailed) {
            return error;
        }
        ApiError {
            message: text(&error.message),
            ..error
        }
        .marked(ErrorMark::SaysWhatFailed)
    }
}

/// For a step whose action puts its own sentence on each error.
pub fn already_said(message: &str) -> String {
    message.to_owned()
}

#[cfg(test)]
#[path = "failure_tests.rs"]
mod tests;
