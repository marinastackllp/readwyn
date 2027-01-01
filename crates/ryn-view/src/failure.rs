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

/// Two changes can have equal busy lines: the target tells them apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    line: String,
    target: String,
}

impl Step {
    pub fn of(line: &str, target: impl std::fmt::Debug) -> Self {
        Self {
            line: line.to_owned(),
            target: format!("{target:?}"),
        }
    }

    pub fn line(&self) -> &str {
        &self.line
    }
}

/// For a step that has only one target.
impl From<&str> for Step {
    fn from(line: &str) -> Self {
        Self {
            line: line.to_owned(),
            target: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Failure {
    text: String,
    step: Option<Step>,
    ends_with_next: bool,
}

/// The failures that the user did not dismiss, oldest first.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Failures(Vec<Failure>);

impl Failures {
    pub fn add(&mut self, text: String) {
        self.add_of(text, None);
    }

    pub fn add_of(&mut self, text: String, step: Option<Step>) {
        let is_same = |failure: &Failure| failure.text == text && failure.step == step;
        if !self.0.iter().any(is_same) {
            self.0.push(Failure {
                text,
                step,
                ends_with_next: false,
            });
        }
    }

    /// The failures of two steps can have equal words.
    fn texts(&self) -> Vec<&str> {
        let mut texts = Vec::new();
        for failure in &self.0 {
            if !texts.contains(&failure.text.as_str()) {
                texts.push(&failure.text);
            }
        }
        texts
    }

    pub fn text(&self) -> Option<String> {
        let texts = self.texts();
        let (first, more) = texts.split_at(texts.len().min(MAX_SHOWN));
        let shown = ryn_text::join_sentences(first.iter().copied());
        match more.len() {
            0 => (!first.is_empty()).then_some(shown),
            more => Some(ryn_text::text!(
                "window-toast-more-failures",
                shown = shown,
                more = more
            )),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// The failures that [`Self::text`] gave only as a number stay.
    pub fn dismiss_shown(&mut self) {
        let shown = self.texts().into_iter().take(MAX_SHOWN);
        let shown: Vec<String> = shown.map(str::to_owned).collect();
        self.0.retain(|failure| !shown.contains(&failure.text));
    }

    pub fn end(&mut self, text: &str) {
        self.0.retain(|failure| failure.text != text);
    }

    /// The next message tells how the new try of `step` ended.
    pub fn try_again(&mut self, step: &Step) {
        for failure in &mut self.0 {
            failure.ends_with_next |= failure.step.as_ref() == Some(step);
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
