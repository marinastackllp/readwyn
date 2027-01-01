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

/// Three long failures already fill more than half of a window that is 400 px high.
const MAX_SHOWN: usize = 3;

#[derive(Debug, Clone, PartialEq)]
struct Failure {
    text: String,
    step: Option<String>,
    ends_with_next: bool,
}

/// The failures that the user did not dismiss, oldest first.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Failures(Vec<Failure>);

impl Failures {
    pub fn add(&mut self, text: String) {
        self.add_of(text, None);
    }

    /// `step` is the busy line of the step that failed.
    pub fn add_of(&mut self, text: String, step: Option<String>) {
        if self.0.iter().any(|failure| failure.text.contains(&text)) {
            return;
        }
        self.end(|older| text.contains(older));
        self.0.push(Failure {
            text,
            step,
            ends_with_next: false,
        });
    }

    pub fn text(&self) -> Option<String> {
        let texts = self.0.iter().map(|failure| failure.text.as_str());
        let first = ryn_text::join_sentences(texts.take(MAX_SHOWN));
        match self.0.len() {
            0 => None,
            n if n <= MAX_SHOWN => Some(first),
            n => Some(ryn_text::text!(
                "core-health-more-problems",
                first = first,
                more = n - MAX_SHOWN
            )),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn end(&mut self, ends: impl Fn(&str) -> bool) {
        self.0.retain(|failure| !ends(&failure.text));
    }

    /// The next message tells how the new try of `step` ended.
    pub fn try_again(&mut self, step: &str) {
        for failure in &mut self.0 {
            failure.ends_with_next |= failure.step.as_deref() == Some(step);
        }
    }

    /// For a failure that its Undo shows again.
    pub fn end_with_next(&mut self, text: &str) {
        for failure in &mut self.0 {
            failure.ends_with_next |= failure.text == text;
        }
    }

    pub fn next_comes(&mut self) {
        self.0.retain(|failure| !failure.ends_with_next);
    }
}

#[cfg(test)]
#[path = "failure_tests.rs"]
mod tests;
