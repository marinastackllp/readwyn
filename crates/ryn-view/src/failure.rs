use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;
use std::path::{Path, PathBuf};

use ryn_api::health::{Check, FixRequest};
use ryn_api::{
    ApiError, BookId, Connection, CrashReport, ErrorMark, JobId, Level, LibraryId, SyncDirection,
    UpdateNotice,
};
use ryn_library3d::Tier;

use crate::book::BookField;
use crate::settings::notices::Setting;
use crate::sync::DeviceIdentity;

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

/// The computer that the calls for a library go to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Computer(Option<String>);

impl From<&Connection> for Computer {
    fn from(connection: &Connection) -> Self {
        Self(match &connection.target {
            ryn_api::Target::AnotherMac { address } if connection.shows_another_mac() => {
                Some(address.clone())
            }
            _ => None,
        })
    }
}

/// Where a change goes. Two computers can have equal ids of libraries, books, and e-readers: a copy
/// of the data of one computer can be on the other one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// This computer, whatever library the app shows.
    App,
    Computer(Computer),
    Library(Computer, LibraryId),
}

impl Place {
    pub fn computer(connection: &Connection) -> Self {
        Self::Computer(connection.into())
    }

    pub fn library(connection: &Connection, library: &LibraryId) -> Self {
        Self::Library(connection.into(), library.clone())
    }
}

/// The thing that the user changes. The order of its parts must not count: the user can sort the
/// list on the screen between two tries. Thus a `Vec` is no target. Do not add a type that holds
/// one: give its parts.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is no target of a `Step`",
    note = "give a list as a `BTreeSet`, and use `Step::only` if there is nothing to name"
)]
pub trait Target: Debug {}

impl<T: Target + ?Sized> Target for &T {}
impl<T: Target> Target for Option<T> {}
impl<A: Target, B: Target> Target for (A, B) {}
impl<T: Target> Target for BTreeSet<T> {}

macro_rules! targets {
    ($($one:ty),+ $(,)?) => { $(impl Target for $one {})+ };
}

targets![
    str,
    String,
    Path,
    PathBuf,
    i32,
    u32,
    u64,
    BookId,
    JobId,
    Level,
    Check,
    FixRequest,
    BookField,
    DeviceIdentity,
    SyncDirection,
    Setting<'_>,
    CrashReport,
    UpdateNotice,
    Tier,
];

/// Two steps are equal if they change the same thing at the same place. The target is that thing,
/// without the value that the user gives it: a second try can have another value.
#[derive(Debug, Clone)]
pub struct Step {
    name: String,
    place: Place,
    target: String,
    line: Option<String>,
}

impl PartialEq for Step {
    fn eq(&self, other: &Self) -> bool {
        (&self.name, &self.place, &self.target) == (&other.name, &other.place, &other.target)
    }
}

impl Eq for Step {}

impl Step {
    pub fn of(line: &str, place: Place, target: impl Target) -> Self {
        Self::quiet(line, place, target).with_line(line)
    }

    /// For a step that shows no busy line.
    pub fn quiet(name: &str, place: Place, target: impl Target) -> Self {
        Self {
            target: format!("{target:?}"),
            ..Self::only(name, place)
        }
    }

    /// For a change of which the place has only one.
    pub fn only(name: &str, place: Place) -> Self {
        Self {
            name: name.to_owned(),
            place,
            target: String::new(),
            line: None,
        }
    }

    /// For a step whose tries can have different busy lines.
    pub fn with_line(self, line: &str) -> Self {
        Self {
            line: Some(line.to_owned()),
            ..self
        }
    }

    pub(crate) fn line(&self) -> Option<&str> {
        self.line.as_deref()
    }
}

/// The production code must name the place.
#[cfg(test)]
impl From<&str> for Step {
    fn from(line: &str) -> Self {
        Self::only(line, Place::App).with_line(line)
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
    of: String,
    place: Place,
    before: BTreeMap<String, String>,
    changed: Vec<String>,
    now: BTreeMap<String, String>,
}

impl Try {
    /// `before` and `now` give the value of each field by its path.
    pub fn of_fields(
        of: &str,
        place: Place,
        before: &BTreeMap<String, String>,
        now: BTreeMap<String, String>,
    ) -> Self {
        let paths = before
            .keys()
            .chain(now.keys().filter(|p| !before.contains_key(*p)));
        let changed = paths.filter(|path| before.get(*path) != now.get(*path));
        Try::Fields(FieldsTry {
            of: of.to_owned(),
            place,
            changed: changed.cloned().collect(),
            before: before.clone(),
            now,
        })
    }

    /// The store of this try holds the choices of the `open` ones too. If the library refuses it,
    /// those are lost with it.
    pub(crate) fn with_those_of(self, open: &[Try]) -> Self {
        let Try::Fields(now) = &self else {
            return self;
        };
        let first = open.iter().find_map(|open| match open {
            Try::Fields(open) if (&open.of, &open.place) == (&now.of, &now.place) => {
                Some(&open.before)
            }
            _ => None,
        });
        match first {
            Some(before) => Self::of_fields(&now.of, now.place.clone(), before, now.now.clone()),
            None => self,
        }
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
                let path = fields.path_of(step);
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
                    let path = fields.path_of(step);
                    path.is_some_and(|path| fields.step(path) == *step)
                }
            }
    }
}

impl FieldsTry {
    fn step(&self, path: &str) -> Step {
        let name = format!("{}{path}", self.of);
        Step::quiet(&name, self.place.clone(), self.now.get(path))
    }

    fn path_of<'a>(&self, step: &'a Step) -> Option<&'a str> {
        let path = step.name.strip_prefix(&self.of);
        path.filter(|_| step.place == self.place)
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Failure {
    text: String,
    step: Option<Step>,
    is_tried_again: bool,
    /// The toast has the button of its Undo.
    has_undo: bool,
}

/// The failures that the user did not dismiss, oldest first.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Failures(Vec<Failure>);

impl Failures {
    pub(crate) fn add(&mut self, text: String) {
        self.add_of(text, None);
    }

    pub(crate) fn add_of(&mut self, text: String, step: Option<Step>) {
        self.0.push(Failure {
            text,
            step,
            is_tried_again: false,
            has_undo: false,
        });
    }

    pub(crate) fn add_with_undo(&mut self, text: String, step: Option<Step>) {
        self.add_of(text, step);
        if let Some(added) = self.0.last_mut() {
            added.has_undo = true;
        }
    }

    pub(crate) fn append(&mut self, mut later: Failures) {
        self.0.append(&mut later.0);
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

    /// The failures that the toast names, and the number of the others. Without its name, the
    /// "Dismiss" of the toast would end an Undo of which the user knows nothing.
    fn named(&self) -> (Vec<&str>, usize) {
        let mut texts = self.texts();
        let more = texts.len().saturating_sub(MAX_SHOWN);
        let of_undo = self.0.iter().find(|failure| failure.has_undo);
        let at = of_undo.and_then(|failure| texts.iter().position(|text| *text == failure.text));
        if let Some(at) = at.filter(|at| *at >= MAX_SHOWN) {
            texts.swap(MAX_SHOWN - 1, at);
        }
        texts.truncate(MAX_SHOWN);
        (texts, more)
    }

    pub fn text(&self) -> Option<String> {
        let (named, more) = self.named();
        let shown = ryn_text::join_sentences(named.iter().copied());
        match more {
            0 => (!named.is_empty()).then_some(shown),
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

    /// The failures that [`Self::text`] gave only as a number stay.
    pub(crate) fn dismiss_shown(&mut self) {
        let shown: Vec<String> = self.named().0.into_iter().map(str::to_owned).collect();
        self.0.retain(|failure| !shown.contains(&failure.text));
    }

    pub(crate) fn end(&mut self, text: &str) {
        self.0.retain(|failure| failure.text != text);
    }

    pub(crate) fn end_saved(&mut self, tried: &Try) {
        self.end_steps(|step| tried.saves(step));
    }

    pub(crate) fn add_refused(&mut self, tried: &Try, text: &str) {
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
    pub(crate) fn try_again(&mut self, step: &Step) {
        for failure in &mut self.0 {
            failure.is_tried_again |= failure.step.as_ref() == Some(step);
        }
    }

    pub(crate) fn end_with_undo(&mut self, text: &str) {
        self.0
            .retain(|failure| !(failure.has_undo && failure.text == text));
    }

    pub(crate) fn end_those_with_undo(&mut self) {
        self.0.retain(|failure| !failure.has_undo);
    }

    /// The new try of `step` ended, and each failure of it that came since then stays.
    pub(crate) fn end_tried_again(&mut self, step: &Step) {
        self.0
            .retain(|failure| !(failure.is_tried_again && failure.step.as_ref() == Some(step)));
    }

    /// The Undo of a failure shows it again.
    pub(crate) fn next_comes(&mut self) {
        self.0
            .retain(|failure| !failure.is_tried_again && !failure.has_undo);
    }
}

#[cfg(test)]
#[path = "failure_tests.rs"]
mod tests;
