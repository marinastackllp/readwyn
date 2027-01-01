use std::collections::BTreeMap;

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

/// One try to save a setting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Try {
    One(Step),
    Fields(FieldsTry),
}

impl From<Step> for Try {
    fn from(step: Step) -> Self {
        Try::One(step)
    }
}

/// A store of settings that are stored together: it can save more than the user changed, and each
/// field is a setting of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldsTry {
    of: &'static str,
    changed: Vec<String>,
    now: BTreeMap<String, String>,
}

impl Try {
    /// `before` and `now` give the value of each field by its path.
    pub fn of_fields(
        of: &'static str,
        before: &BTreeMap<String, String>,
        now: BTreeMap<String, String>,
    ) -> Self {
        let paths = before
            .keys()
            .chain(now.keys().filter(|p| !before.contains_key(*p)));
        let changed = paths.filter(|path| before.get(*path) != now.get(*path));
        Try::Fields(FieldsTry {
            of,
            changed: changed.cloned().collect(),
            now,
        })
    }

    fn steps(&self) -> Vec<Step> {
        match self {
            Try::One(step) => vec![step.clone()],
            // The user tries a refused value again.
            Try::Fields(fields) if fields.changed.is_empty() => {
                fields.now.keys().map(|path| fields.step(path)).collect()
            }
            Try::Fields(fields) => fields
                .changed
                .iter()
                .map(|path| fields.step(path))
                .collect(),
        }
    }

    fn replaces(&self, step: &Step) -> bool {
        match self {
            Try::One(one) => one == step,
            Try::Fields(fields) => {
                let path = step.line.strip_prefix(fields.of);
                path.is_some_and(|path| fields.changed.iter().any(|changed| changed == path))
            }
        }
    }

    /// A load can take a refused value away from the screen: then a later store does not have it.
    fn saves(&self, step: &Step) -> bool {
        self.replaces(step)
            || match self {
                Try::One(_) => false,
                Try::Fields(fields) => {
                    let path = step.line.strip_prefix(fields.of);
                    path.is_some_and(|path| fields.step(path) == *step)
                }
            }
    }
}

impl FieldsTry {
    fn step(&self, path: &str) -> Step {
        Step::of(&format!("{}{path}", self.of), self.now.get(path))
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

    pub fn end_saved(&mut self, tried: &Try) {
        self.end_steps(|step| tried.saves(step));
    }

    pub fn add_refused(&mut self, tried: &Try, text: &str) {
        let steps = tried.steps();
        self.end_steps(|step| tried.replaces(step) || steps.contains(step));
        for step in steps {
            self.add_of(text.to_owned(), Some(step));
        }
    }

    fn end_steps(&mut self, ends: impl Fn(&Step) -> bool) {
        self.0
            .retain(|failure| !failure.step.as_ref().is_some_and(&ends));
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
