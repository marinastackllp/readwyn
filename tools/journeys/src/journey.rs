//! The journey file: one JSON file for each journey in `tools/journeys/journeys/<id>.json`
//! (`docs/journeys.md`, "The format of a journey").
//!
//! A journey has books, steps, and fault runs. A step has a name, one verb, the errors that
//! it expects, and the checks of the saved data that hold after it. A fault run names its
//! kind, the step at which it happens, the steps of the recovery, and its checks. The parts
//! that the e-reader staging (piece A) and the faults E, D, and N (piece B) build are read
//! here and refused as "not built yet" by their own modules (`crate::device`,
//! `crate::faults`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

use serde::Deserialize;

pub type Result<T> = std::result::Result<T, String>;

/// The longest deadline that a step can ask for (`limit`).
pub const LONGEST_STEP: u64 = 300;

/// One journey.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Journey {
    /// The name of the file without `.json`.
    pub id: String,
    /// One sentence: what the user does.
    pub about: String,
    /// The language of the system and of the app: the names of the controls resolve in it.
    /// `run --language` and `guest --language` give another one.
    #[serde(default = "english")]
    pub language: String,
    /// The books that the guest writes into the Downloads folder before the first step.
    #[serde(default)]
    pub books: Vec<Book>,
    /// The folder of the Downloads folder where the guest writes a calibre library before
    /// the first step: the standard library of `crates/ryn-fixtures`, 8 books
    /// (`crate::books::write_calibre`).
    #[serde(default)]
    pub calibre: Option<String>,
    /// The e-reader of the journey: a clone of an image (piece A, `crate::device`).
    #[serde(default)]
    pub device: Option<crate::device::Section>,
    /// The other computer: a `ryn-server` process with books (`crate::server`).
    #[serde(default)]
    pub server: Option<crate::server::Section>,
    /// The saved home of a released build that the journey starts from (`crate::home`).
    #[serde(default)]
    pub home: Option<crate::home::Seed>,
    pub steps: Vec<Step>,
    /// The fault runs of the journey, by name.
    #[serde(default)]
    pub faults: BTreeMap<String, Fault>,
}

fn english() -> String {
    "en".to_owned()
}

/// A book of the Downloads folder, made by `crates/ryn-fixtures`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Book {
    /// The file name in the Downloads folder, for example `harbour.epub`.
    pub file: String,
    #[serde(default)]
    pub format: BookFormat,
    /// A duplicate: the same bytes as the book `copy_of` (a file name of an earlier book),
    /// under the name `file`. The other fields are not given.
    #[serde(default)]
    pub copy_of: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    /// The chapters of prose, or the pages of a comic.
    #[serde(default = "eight")]
    pub chapters: usize,
    /// The paragraphs of each chapter.
    #[serde(default = "twenty")]
    pub paragraphs: usize,
    /// Each chapter of prose starts with a heading of its title in the contents ("Chapter
    /// 4"), so that a step can read the start of a chapter on the page.
    #[serde(default)]
    pub headings: bool,
}

/// The format of a book of a journey.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BookFormat {
    #[default]
    Epub,
    Kepub,
    Mobi,
    Pdf,
    /// A comic of `chapters` pages.
    Cbz,
    /// A file with the name of a book that no reader opens: bytes that are no book.
    Broken,
}

fn eight() -> usize {
    8
}

fn twenty() -> usize {
    20
}

/// One step of the user: `name`, one verb as a key, and the optional keys `checks`,
/// `errors`, and `limit`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(try_from = "serde_json::Map<String, serde_json::Value>")]
pub struct Step {
    pub name: String,
    pub verb: Verb,
    /// The checks of the saved data after the step. They run while the app is closed: a
    /// step with checks is a `quit` or comes after one.
    pub checks: Vec<Check>,
    /// The errors that the app may show from this step to the end of the journey. Each
    /// other error fails the journey (`docs/journeys.md`, "Errors of the app").
    pub errors: Vec<Expected>,
    /// The deadline of the wait of the step, in seconds, if it is not the default.
    pub limit: Option<u64>,
}

impl TryFrom<serde_json::Map<String, serde_json::Value>> for Step {
    type Error = String;

    /// A step has exactly one verb: a key that is no verb is an error, as a misspelt key
    /// is.
    fn try_from(mut map: serde_json::Map<String, serde_json::Value>) -> Result<Step> {
        let name = match map.remove("name") {
            Some(serde_json::Value::String(name)) => name,
            _ => return Err("a step has a name".into()),
        };
        let mut take = |key: &str| map.remove(key);
        let checks = match take("checks") {
            Some(value) => {
                serde_json::from_value(value).map_err(|e| format!("step {name:?}: {e}"))?
            }
            None => Vec::new(),
        };
        let errors = match take("errors") {
            Some(value) => {
                serde_json::from_value(value).map_err(|e| format!("step {name:?}: {e}"))?
            }
            None => Vec::new(),
        };
        let limit = match take("limit") {
            Some(value) => Some(
                serde_json::from_value(value).map_err(|e| format!("step {name:?}: limit: {e}"))?,
            ),
            None => None,
        };
        if map.len() != 1 {
            let keys: Vec<&String> = map.keys().collect();
            return Err(format!("step {name:?} has one verb, not {keys:?}"));
        }
        let verb = serde_json::from_value(serde_json::Value::Object(map))
            .map_err(|e| format!("step {name:?}: {e}"))?;
        Ok(Step {
            name,
            verb,
            checks,
            errors,
            limit,
        })
    }
}

/// The verb of a step: the one thing that the user does. Each verb waits for its own
/// condition, with the deadline of the step.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Verb {
    /// Starts the installed app and waits for its main window.
    Start {},
    /// Quits with the shortcut of the system (Ctrl+Q, ⌘Q) and waits for the end of the
    /// process.
    Quit {},
    /// Presses a control with the action of the tree.
    Press(Target),
    /// Clicks the middle of a control, by the bounds of its node, with the pointer of the
    /// system.
    Click(Target),
    /// Gives the keyboard focus to a control, and waits until the tree says that it has it.
    Focus(Target),
    /// Sends keys, for example `right` or `primary-q` (`primary` is Ctrl on Linux and ⌘ on
    /// macOS), `times` times. The keys go to the window of the app when it is active.
    Key(Keys),
    /// Types text into the control that has the focus, and waits until its value holds the
    /// text. `{server}` in the text is the address of the other computer, and
    /// `{server-code}` a new pairing code of it (`crate::server`). With `clears`, the app
    /// takes the text and empties the field, as the field of a pairing code does after its
    /// sixth digit: the step waits until no control holds the text, and the next step sees
    /// what the app did with it.
    Type {
        text: String,
        #[serde(default)]
        clears: bool,
    },
    /// Selects text with keys (for example `shift-right` 12 times), and waits until the
    /// control that has the focus has a selection, which matches `text` if it is given.
    Select(Selection),
    /// Chooses a file in the open dialog of the system that the step before opened, and
    /// waits until the dialog is gone.
    OpenFile { file: String },
    /// Waits until a control is in the tree.
    See(Target),
    /// Waits until no control of the target is in the tree. An earlier step of the journey
    /// saw the control.
    Gone(Target),
    /// Runs `readwyn-cli` with the arguments and checks its answer. It runs while the app is
    /// closed or open, as a user in a terminal does.
    Cli(CliCall),
    /// Waits until a condition holds, read again each [`crate::wait::POLL`].
    Wait(WaitFor),
    /// Connects the e-reader of the journey (piece A, `crate::device`).
    Connect {},
    /// Ejects the e-reader of the journey as the system does (piece A, `crate::device`).
    Eject {},
    /// Cuts the network to the other computer with the injector of the fault N
    /// (`crate::faults`), and keeps it cut over a quit and a start, until `restore_network`
    /// or the end of the run.
    CutNetwork {},
    /// Lets the network to the other computer through again.
    RestoreNetwork {},
}

/// The condition of a `wait` step.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum WaitFor {
    /// The answer of `readwyn-cli` holds each `expect`, for example `jobs` shows no job.
    Cli(CliCall),
    /// The `server` check holds: the other computer has the change.
    Server(CliCall),
    /// The `queue_empty` check holds: the app sent each change that waited for the other
    /// computer. A start shows the waiting changes only after the first check of the
    /// connection, so a `gone` of their notice does not prove the end of the flush.
    QueueEmpty {},
}

impl WaitFor {
    /// The check that the wait reads, for `server` and `queue_empty`.
    pub fn check(&self) -> Option<Check> {
        match self {
            WaitFor::Cli(_) => None,
            WaitFor::Server(call) => Some(Check::Server(call.clone())),
            WaitFor::QueueEmpty {} => Some(Check::QueueEmpty {}),
        }
    }
}

/// The control of a step: its role and its name, never its place or its pixels.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    /// A role of `ryn_ax_probe::tree`, for example `button`, `text`, or `textfield`.
    pub role: String,
    pub name: Name,
    /// The value of the control: the text of a text field, or the number of a slider.
    #[serde(default)]
    pub value: Option<Name>,
    /// The control differs from saved values: its whole name (a saved key), or the text
    /// of holes of its name (a map from an argument of a hole to a saved key).
    #[serde(default)]
    pub unlike: Option<Unlike>,
    /// Saves the name of the found control under this key for a later step.
    #[serde(default)]
    pub save: Option<String>,
    /// Saves the text of each hole of the name (`#` or `*`, by the name of its argument)
    /// under a key: `{"page": "page"}` keeps the page number of "p. 6 of 66".
    #[serde(default)]
    pub keep: BTreeMap<String, String>,
    /// Takes the n-th match (from 1), in the order of a screen reader. Without it, two
    /// matches fail the step: the target is not clear.
    #[serde(default)]
    pub nth: Option<usize>,
}

/// The values that a control of a target differs from.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Unlike {
    /// The whole name differs from the saved value of the key.
    Name(String),
    /// The text of each hole differs from the saved value of its key: `{"page":
    /// "page-number"}` waits for another page number, whatever the total.
    Holes(BTreeMap<String, String>),
}

impl Unlike {
    /// The saved keys that it reads.
    pub fn keys(&self) -> Vec<&str> {
        match self {
            Unlike::Name(key) => vec![key.as_str()],
            Unlike::Holes(holes) => holes.values().map(String::as_str).collect(),
        }
    }
}

/// The name of a control.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Name {
    Message(MessageName),
    Text(TextName),
    Saved(SavedName),
    Any(AnyName),
    Keys(KeysName),
}

/// A message of `locales/<language>/`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MessageName {
    pub id: String,
    /// Each argument of the message: a value, `#` for a number, `*` for any text, or a
    /// name (a message that the app puts into this one).
    #[serde(default)]
    pub args: BTreeMap<String, ArgValue>,
    /// The name holds the message, and more.
    #[serde(default)]
    pub part: bool,
}

/// The value of an argument of a message.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum ArgValue {
    Text(String),
    Name(Box<Name>),
}

/// The label of the keys of a shortcut on the system of the guest, in the language of the
/// journey: `{"keys": "⌘F"}` is "⌘F" on macOS and "Ctrl+F" on Linux
/// (`ryn_text::keys::key_label`). The tooltip of a control names its shortcut so.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeysName {
    /// The shortcut as macOS writes it.
    pub keys: String,
}

/// Text of the data, for example the title of a book of the journey.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextName {
    pub text: String,
    /// The name holds the text, and more.
    #[serde(default)]
    pub part: bool,
}

/// One of several names, for example the label of a button and its tooltip: a narrow
/// window shows some buttons of the reader as icons, named by their tooltip.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnyName {
    pub any: Vec<Name>,
}

/// The value that an earlier step saved.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedName {
    pub saved: String,
    /// The name holds the value, and more: for example the button of a book holds its
    /// title.
    #[serde(default)]
    pub part: bool,
}

/// The keys of a `key` step.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Keys {
    pub keys: String,
    #[serde(default = "one")]
    pub times: u32,
}

/// The keys of a `select` step, and the text that they select.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    pub keys: String,
    #[serde(default = "one")]
    pub times: u32,
    #[serde(default)]
    pub text: Option<Name>,
}

fn one() -> u32 {
    1
}

/// A call of `readwyn-cli`. `{downloads}` in an argument is the Downloads folder,
/// `{server}` the address of the other computer, and `{server-code}` a new pairing code of
/// it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CliCall {
    pub args: Vec<String>,
    /// The values of the JSON answer. An empty list checks only the exit status 0.
    #[serde(default)]
    pub expect: Vec<Expect>,
}

/// One value of a JSON answer or a JSON file, with one test.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expect {
    /// A JSON pointer (RFC 6901), for example `/books/0/progress`.
    pub pointer: String,
    /// The value is this JSON value (not `null`: use `present`).
    #[serde(default)]
    pub equals: Option<serde_json::Value>,
    /// The value is a number greater than this.
    #[serde(default)]
    pub above: Option<f64>,
    /// The value is there and is not `null` (`true`), or it is missing or `null` (`false`).
    #[serde(default)]
    pub present: Option<bool>,
    /// The value is the value that a step saved from the screen: the same number (a saved
    /// "1,204" is 1204), or the same text.
    #[serde(default)]
    pub equals_saved: Option<String>,
}

/// A check of the saved data, after the app ended.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Check {
    /// `readwyn-cli` with the arguments: the command host reads the libraries.
    Cli(CliCall),
    /// The files of the libraries: each log line whole with its CRC-32, and each blob with
    /// the hash of its name. `library check` of `readwyn-cli` runs too.
    Files {},
    /// A JSON file of the app folder, for example `settings.json`, with tests of its
    /// values.
    File { path: String, expect: Vec<Expect> },
    /// The database of the e-reader: `PRAGMA integrity_check` and the SQL of the journey
    /// (piece A, `crate::device`).
    DeviceSql {
        sql: String,
        expect: serde_json::Value,
    },
    /// `ryn-check` with the arguments on the other computer (`crate::server`): its data, as
    /// its owner sees it. The answer is the JSON line of the command, `{"command": ...,
    /// "ok": ...}`, or the list of the lines of several commands.
    Server(CliCall),
    /// No change waits for the other computer: each `Offline/*/queue.jsonl` of the app
    /// folder is missing or has no line.
    QueueEmpty {},
}

/// An error of the app that a step expects: an alert (an error toast) by its name, or a
/// line of `app.log` that holds the text.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Expected {
    Alert(Name),
    Log(String),
}

/// A fault run: the journey runs until the fault step, the fault happens, the app starts
/// again (the recovery), and the checks hold.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fault {
    pub kind: FaultKind,
    /// The fault happens after this step ends.
    #[serde(default)]
    pub after: Option<String>,
    /// The fault happens during this step, when `when` holds.
    #[serde(default)]
    pub during: Option<String>,
    #[serde(default)]
    pub when: Option<Trigger>,
    /// The steps after the restart: the runner starts the app and sees its main window,
    /// then these steps see the library and the book at the saved place. Then the runner
    /// quits the app and runs the checks.
    #[serde(default)]
    pub recover: Vec<Step>,
    /// The checks after the recovery, besides the checks of the steps before the fault and
    /// the check of the files.
    #[serde(default)]
    pub checks: Vec<Check>,
    /// The messages of `locales/` that show the fault: one ID or a list. Without it, the
    /// messages of the kind (`docs/journeys.md`, "Faults").
    #[serde(default)]
    pub message: Option<Messages>,
}

/// One message ID, or a list.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Messages {
    One(String),
    Many(Vec<String>),
}

impl Messages {
    pub fn ids(&self) -> Vec<&str> {
        match self {
            Messages::One(id) => vec![id.as_str()],
            Messages::Many(ids) => ids.iter().map(String::as_str).collect(),
        }
    }
}

/// The condition of a fault during a step.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Trigger {
    /// A file of a library changes: the first write of the step. With `path`, a file in
    /// that folder of the app folder changes instead, for example `Offline`: the queue of
    /// the changes for the other computer.
    Write {
        #[serde(default)]
        path: Option<String>,
    },
    /// The answer of `readwyn-cli` holds each `expect`, for example `jobs` shows 3 of 20.
    Cli(CliCall),
    /// A file on the connected e-reader changes: the first event of a file of its volume
    /// from the start of the action. With `path`, of that folder of the volume, for example
    /// `Books` or `.kobo`.
    DeviceWrite {
        #[serde(default)]
        path: Option<String>,
    },
}

/// The kinds of fault (`docs/journeys.md`, "Faults").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum FaultKind {
    /// The app is killed (`SIGKILL`).
    K,
    /// The e-reader goes away.
    E,
    /// The disk is full (piece B).
    D,
    /// The network ends (piece B).
    N,
}

/// What the steps before a step did, for the rules of a journey file.
#[derive(Default)]
struct Context<'a> {
    names: BTreeSet<&'a str>,
    saved: BTreeSet<&'a str>,
    /// The role and the name of each control that a step found.
    seen: Vec<(&'a str, &'a Name)>,
    /// True while a `cut_network` holds.
    cut: bool,
    /// True while the e-reader is connected: after a `connect`, before an `eject`.
    connected: bool,
}

impl Verb {
    /// True for a verb that acts on the app, and not only waits: a fault can happen during
    /// it.
    pub fn acts(&self) -> bool {
        matches!(
            self,
            Verb::Quit {}
                | Verb::Press(_)
                | Verb::Click(_)
                | Verb::Key(_)
                | Verb::Type { .. }
                | Verb::Select(_)
                | Verb::OpenFile { .. }
                | Verb::Connect {}
                | Verb::Eject {}
                | Verb::CutNetwork {}
                | Verb::RestoreNetwork {}
        )
    }
}

impl Journey {
    /// The saved home of this run of a journey on saved homes (`crate::host::expand`).
    pub fn saved_home(&self) -> Option<&crate::home::Listed> {
        self.home.as_ref().and_then(|home| home.saved.as_ref())
    }

    /// The name of this run of the journey: its id, and the build of its saved home.
    pub fn run_id(&self) -> String {
        match self.saved_home() {
            Some(saved) => format!("{}-{}", self.id, saved.build),
            None => self.id.clone(),
        }
    }

    /// Reads and checks a journey file.
    pub fn read(path: &Path) -> Result<Journey> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Journey::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Parses and checks the text of a journey file.
    pub fn parse(text: &str) -> Result<Journey> {
        let journey: Journey = serde_json::from_str(text).map_err(|e| e.to_string())?;
        journey.validate()?;
        Ok(journey)
    }

    /// The rules that serde does not hold (`docs/journeys.md`, "The rules of a journey
    /// file").
    pub fn validate(&self) -> Result<()> {
        if self.steps.is_empty() {
            return Err("a journey has steps".into());
        }
        self.validate_books()?;
        if let Some(device) = &self.device {
            crate::device::validate(device)?;
        }
        if let Some(server) = &self.server {
            crate::server::validate(server)?;
        }
        if let Some(home) = &self.home {
            crate::home::validate(home)?;
        }
        let mut context = Context::default();
        // The steps of a journey on a saved home read the values of its record.
        for key in self.home.iter().flat_map(|home| &home.values) {
            context.saved.insert(key);
        }
        let mut open = false;
        for step in &self.steps {
            open = self.validate_step(step, open, &mut context)?;
        }
        for (name, fault) in &self.faults {
            self.validate_fault(name, fault)
                .map_err(|e| format!("fault {name:?}: {e}"))?;
        }
        Ok(())
    }

    fn validate_books(&self) -> Result<()> {
        let mut files = BTreeSet::new();
        for book in &self.books {
            if !files.insert(book.file.as_str()) {
                return Err(format!("two books have the file {:?}", book.file));
            }
            match &book.copy_of {
                Some(other) if !files.contains(other.as_str()) || other == &book.file => {
                    return Err(format!(
                        "book {:?} copies {other:?}, which is no book before it",
                        book.file
                    ));
                }
                Some(other)
                    if self
                        .books
                        .iter()
                        .any(|b| &b.file == other && b.copy_of.is_some()) =>
                {
                    return Err(format!(
                        "book {:?} copies {other:?}, which is a copy: name its original",
                        book.file
                    ));
                }
                Some(_) if book.title.is_some() || book.author.is_some() => {
                    return Err(format!(
                        "book {:?} is a copy: it has no title and no author of its own",
                        book.file
                    ));
                }
                Some(_) => {}
                None if book.format != BookFormat::Broken
                    && (book.title.is_none() || book.author.is_none()) =>
                {
                    return Err(format!("book {:?} has a title and an author", book.file));
                }
                None => {}
            }
        }
        if let Some(folder) = &self.calibre {
            let plain = !folder.is_empty()
                && folder != "."
                && folder != ".."
                && !folder.contains(['/', '\\']);
            if !plain {
                return Err(format!(
                    "calibre names a folder of the Downloads folder, not {folder:?}"
                ));
            }
            if files.contains(folder.as_str()) {
                return Err(format!("calibre and a book have the name {folder:?}"));
            }
        }
        Ok(())
    }

    /// Checks one step in its place: `open` says whether the app runs before it. It gives
    /// whether the app runs after it.
    fn validate_step<'a>(
        &self,
        step: &'a Step,
        open: bool,
        context: &mut Context<'a>,
    ) -> Result<bool> {
        let at = |e: String| format!("step {:?}: {e}", step.name);
        if !context.names.insert(step.name.as_str()) {
            return Err(format!("two steps are named {:?}", step.name));
        }
        for key in step.uses() {
            if !context.saved.contains(key) {
                return Err(at(format!(
                    "it uses the saved value {key:?} before a step saves it"
                )));
            }
        }
        if let Some(limit) = step.limit
            && !(1..=LONGEST_STEP).contains(&limit)
        {
            return Err(at(format!(
                "a limit is 1 to {LONGEST_STEP} seconds, not {limit}"
            )));
        }
        let open = match &step.verb {
            Verb::Start {} if open => return Err(at("it starts the app while it runs".into())),
            Verb::Start {} => true,
            Verb::Quit {} if !open => return Err(at("it quits the app while it is closed".into())),
            Verb::Quit {} => false,
            Verb::Cli(_) | Verb::Wait(_) => open,
            Verb::CutNetwork {} | Verb::RestoreNetwork {} => {
                self.validate_cut(&step.verb, context).map_err(at)?;
                open
            }
            Verb::Connect {} | Verb::Eject {} => {
                if self.device.is_none() {
                    return Err(at("the journey has no device".into()));
                }
                context.connected = matches!(step.verb, Verb::Connect {});
                open
            }
            _ if !open => return Err(at("it acts on the window while the app is closed".into())),
            _ => open,
        };
        if let Some(target) = step.target() {
            validate_target(target).map_err(at)?;
            if let Verb::Gone(gone) = &step.verb {
                let seen = context
                    .seen
                    .iter()
                    .any(|(role, name)| *role == gone.role && **name == gone.name);
                if !seen {
                    return Err(at(
                        "gone needs an earlier step that sees the same control (role and name)"
                            .into(),
                    ));
                }
            } else {
                context.seen.push((target.role.as_str(), &target.name));
            }
        }
        if matches!(&step.verb, Verb::OpenFile { file } if file.is_empty()) {
            return Err(at("open_file names a file".into()));
        }
        if let Verb::OpenFile { file } = &step.verb {
            self.validate_placeholders(file).map_err(at)?;
            if file.starts_with('/') || file.split('/').any(|part| part == "..") {
                return Err(at(format!(
                    "open_file names a file of the Downloads folder or of {{device}}, not {file:?}"
                )));
            }
        }
        let texts: Vec<&str> = match &step.verb {
            Verb::OpenFile { file } => vec![file.as_str()],
            Verb::Type { text, .. } => vec![text.as_str()],
            Verb::Cli(call) | Verb::Wait(WaitFor::Cli(call)) => {
                call.args.iter().map(String::as_str).collect()
            }
            _ => Vec::new(),
        };
        if texts.iter().any(|t| t.contains("{device}")) {
            if self.device.is_none() {
                return Err(at("{device} needs a device section".into()));
            }
            if !context.connected {
                return Err(at(
                    "{device} needs the e-reader connected: a connect comes first".into(),
                ));
            }
        }
        if let Verb::Cli(call) | Verb::Wait(WaitFor::Cli(call)) = &step.verb {
            self.validate_call(call).map_err(at)?;
        }
        if let Verb::Wait(wait) = &step.verb
            && let Some(check) = wait.check()
        {
            self.validate_check(&check).map_err(at)?;
        }
        if let Verb::Type { text, .. } = &step.verb {
            self.validate_placeholders(text).map_err(at)?;
        }
        for expect in step.expects() {
            validate_expect(expect).map_err(at)?;
            if let Some(key) = &expect.equals_saved
                && !context.saved.contains(key.as_str())
            {
                return Err(at(format!(
                    "it uses the saved value {key:?} before a step saves it"
                )));
            }
        }
        for check in &step.checks {
            self.validate_check(check).map_err(at)?;
        }
        if !step.checks.is_empty() && open {
            return Err(at(
                "it checks the data while the app runs: put its checks on a quit".into(),
            ));
        }
        for key in step.saves() {
            context.saved.insert(key);
        }
        Ok(open)
    }

    /// A call of `readwyn-cli`: `{server}` and `{server-code}` need the other computer.
    fn validate_call(&self, call: &CliCall) -> Result<()> {
        call.args
            .iter()
            .try_for_each(|a| self.validate_placeholders(a))?;
        call.expect.iter().try_for_each(validate_expect)
    }

    /// `{server}` needs a server section, and `{server-code}` its `code`.
    fn validate_placeholders(&self, text: &str) -> Result<()> {
        if text.contains("{server}") && self.server.is_none() {
            return Err("{server} needs a server section".into());
        }
        if text.contains("{server-code}") && self.server.as_ref().is_none_or(|s| s.code.is_none()) {
            return Err("{server-code} needs the code of the server section".into());
        }
        Ok(())
    }

    /// `cut_network` needs the other computer and no cut; `restore_network` needs a cut.
    fn validate_cut(&self, verb: &Verb, context: &mut Context<'_>) -> Result<()> {
        if self.server.is_none() {
            return Err("the network verbs need a server section".into());
        }
        if self.faults.values().any(|f| f.kind == FaultKind::N) {
            return Err("a journey with cut_network has no fault N: the two cuts are one".into());
        }
        match (verb, context.cut) {
            (Verb::CutNetwork {}, true) => Err("the network is cut already".into()),
            (Verb::RestoreNetwork {}, false) => Err("restore_network needs a cut before it".into()),
            _ => {
                context.cut = matches!(verb, Verb::CutNetwork {});
                Ok(())
            }
        }
    }

    fn validate_check(&self, check: &Check) -> Result<()> {
        match check {
            Check::DeviceSql { .. } if self.device.is_none() => {
                Err("device_sql needs a device section".into())
            }
            Check::DeviceSql { .. } => crate::device::sql_check_built(),
            Check::File { path, .. } if !in_app_folder(path) => Err(format!(
                "a file check names a path in the app folder, not {path:?}"
            )),
            Check::Cli(call) => self.validate_call(call),
            Check::Server(_) if self.server.is_none() => {
                Err("a server check needs a server section".into())
            }
            Check::Server(call) if call.args.is_empty() => {
                Err("a server check names a command of ryn-check".into())
            }
            Check::Server(call) => call.expect.iter().try_for_each(validate_expect),
            _ => check.expects().into_iter().try_for_each(validate_expect),
        }
    }

    fn validate_fault(&self, name: &str, fault: &Fault) -> Result<()> {
        if name.is_empty() || name.contains(['/', ' ']) {
            return Err("a fault name is one word: it names a record folder".into());
        }
        crate::faults::built(fault.kind)?;
        if let Some(messages) = &fault.message {
            crate::faults::validate_messages(fault.kind, &messages.ids())?;
        }
        let (step, during) = match (&fault.after, &fault.during) {
            (Some(step), None) => (step, false),
            (None, Some(step)) => (step, true),
            _ => return Err("a fault has after or during, not both and not neither".into()),
        };
        let index = self
            .steps
            .iter()
            .position(|s| &s.name == step)
            .ok_or_else(|| format!("it names no step {step:?}"))?;
        match (&fault.when, during) {
            (Some(_), false) => return Err("when goes with during, not with after".into()),
            (None, true) => return Err("during needs when: the condition of the fault".into()),
            (Some(Trigger::Cli(call)), true) => self.validate_call(call)?,
            (Some(Trigger::Write { path: Some(path) }), true) if !in_app_folder(path) => {
                return Err(format!(
                    "a write names a folder in the app folder, not {path:?}"
                ));
            }
            (Some(Trigger::DeviceWrite { .. }), true) if self.device.is_none() => {
                return Err("device_write needs a device section".into());
            }
            (Some(Trigger::DeviceWrite { path: Some(path) }), true) if !in_app_folder(path) => {
                return Err(format!(
                    "a device_write names a folder of the e-reader, not {path:?}"
                ));
            }
            _ => {}
        }
        if fault.kind == FaultKind::E && self.device.is_none() {
            return Err("the fault E needs a device section".into());
        }
        // The context at the fault: the steps up to it.
        let mut context = Context::default();
        let mut open = false;
        let mut before = false;
        let mut connected_before = false;
        for s in &self.steps[..=index] {
            before = open;
            connected_before = context.connected;
            open = self.validate_step(s, open, &mut context)?;
        }
        // The e-reader is connected when the fault comes: during the step, it was connected
        // before the step; after the step, it is connected after it.
        let connected = if during {
            connected_before
        } else {
            context.connected
        };
        if !connected
            && (fault.kind == FaultKind::E
                || matches!(fault.when, Some(Trigger::DeviceWrite { .. })))
        {
            return Err(format!(
                "the e-reader is not connected {} {step:?}: a connect comes first",
                if during { "during" } else { "after" }
            ));
        }
        if during {
            if !before {
                return Err(format!("the app does not run during {step:?}"));
            }
            if !self.steps[index].verb.acts() {
                return Err(format!(
                    "{step:?} only waits: a fault during a step needs a step that acts"
                ));
            }
        } else if !open {
            return Err(format!("the app does not run after {step:?}"));
        }
        for s in &self.steps[index + 1..] {
            context.names.insert(s.name.as_str());
        }
        let mut open = true;
        for step in &fault.recover {
            if matches!(step.verb, Verb::Start {}) {
                return Err(format!(
                    "recovery step {:?}: the runner starts the app itself",
                    step.name
                ));
            }
            if !step.checks.is_empty() {
                return Err(format!(
                    "recovery step {:?}: the checks of a fault go into its checks",
                    step.name
                ));
            }
            open = self.validate_step(step, open, &mut context)?;
        }
        for check in &fault.checks {
            self.validate_check(check)?;
            for expect in check.expects() {
                if let Some(key) = &expect.equals_saved
                    && !context.saved.contains(key.as_str())
                {
                    return Err(format!(
                        "a check uses the saved value {key:?}, which no step saves first"
                    ));
                }
            }
        }
        Ok(())
    }

    /// Every name of the journey that resolves in the texts of the language: of the targets,
    /// the selections, and the expected errors of the steps and of the recoveries.
    pub fn names(&self) -> Vec<&Name> {
        let mut names = Vec::new();
        let steps = self
            .steps
            .iter()
            .chain(self.faults.values().flat_map(|f| &f.recover));
        for step in steps {
            if let Some(target) = step.target() {
                names.push(&target.name);
                names.extend(&target.value);
            }
            if let Verb::Select(selection) = &step.verb {
                names.extend(&selection.text);
            }
            for expected in &step.errors {
                if let Expected::Alert(name) = expected {
                    names.push(name);
                }
            }
        }
        names
    }
}

/// True for a path in the app folder: not empty, not absolute, and without `..`.
fn in_app_folder(path: &str) -> bool {
    !(path.is_empty() || path.starts_with('/') || path.contains(".."))
}

fn validate_target(target: &Target) -> Result<()> {
    if target.role.is_empty() {
        return Err("a target has a role".into());
    }
    if target.nth == Some(0) {
        return Err("nth counts from 1".into());
    }
    validate_name(&target.name)?;
    let mut holes = Vec::new();
    target.name.holes(&mut holes);
    let unlike_holes = match &target.unlike {
        Some(Unlike::Holes(map)) if map.is_empty() => {
            return Err("unlike names a saved key or holes".into());
        }
        Some(Unlike::Holes(map)) => map.keys().collect(),
        _ => Vec::new(),
    };
    for hole in target.keep.keys().chain(unlike_holes) {
        if !holes.contains(&hole.as_str()) {
            return Err(format!(
                "keep or unlike names {hole:?}, which is no argument \"#\" or \"*\" of the name"
            ));
        }
    }
    if let Some(value) = &target.value {
        validate_name(value)?;
    }
    Ok(())
}

fn validate_name(name: &Name) -> Result<()> {
    match name {
        Name::Message(m) if m.id.is_empty() => Err("a message name has an id".into()),
        Name::Message(m) => {
            for value in m.args.values() {
                if let ArgValue::Name(name) = value {
                    validate_name(name)?;
                }
            }
            Ok(())
        }
        Name::Text(t) if t.text.is_empty() => Err("a text name has text".into()),
        Name::Any(any) if any.any.is_empty() => Err("an any name has names".into()),
        Name::Any(any) => any.any.iter().try_for_each(validate_name),
        Name::Keys(k) if k.keys.is_empty() => Err("a keys name has keys".into()),
        Name::Text(_) | Name::Saved(_) | Name::Keys(_) => Ok(()),
    }
}

fn validate_expect(expect: &Expect) -> Result<()> {
    let tests = [
        expect.equals.is_some(),
        expect.above.is_some(),
        expect.present.is_some(),
        expect.equals_saved.is_some(),
    ];
    if tests.iter().filter(|t| **t).count() != 1 {
        return Err(format!(
            "the value {:?} has one test of equals, above, present, or equals_saved",
            expect.pointer
        ));
    }
    Ok(())
}

impl Name {
    /// The arguments of the holes of the name (`#` and `*`), also of the names in it.
    fn holes<'a>(&'a self, holes: &mut Vec<&'a str>) {
        if let Name::Message(m) = self {
            for (key, value) in &m.args {
                match value {
                    ArgValue::Text(v) if v == "#" || v == "*" => holes.push(key.as_str()),
                    ArgValue::Name(name) => name.holes(holes),
                    ArgValue::Text(_) => {}
                }
            }
        }
    }

    /// The saved values that the name reads.
    fn saved_keys<'a>(&'a self, keys: &mut Vec<&'a str>) {
        match self {
            Name::Saved(name) => keys.push(name.saved.as_str()),
            Name::Any(any) => any.any.iter().for_each(|n| n.saved_keys(keys)),
            Name::Message(m) => {
                for value in m.args.values() {
                    if let ArgValue::Name(name) = value {
                        name.saved_keys(keys);
                    }
                }
            }
            Name::Text(_) | Name::Keys(_) => {}
        }
    }
}

impl Check {
    /// The tests of the check.
    pub fn expects(&self) -> Vec<&Expect> {
        match self {
            Check::Cli(call) | Check::Server(call) => call.expect.iter().collect(),
            Check::File { expect, .. } => expect.iter().collect(),
            Check::Files {} | Check::DeviceSql { .. } | Check::QueueEmpty {} => Vec::new(),
        }
    }
}

impl Step {
    /// The control of the step, if its verb has one.
    pub fn target(&self) -> Option<&Target> {
        match &self.verb {
            Verb::Press(t) | Verb::Click(t) | Verb::Focus(t) | Verb::See(t) | Verb::Gone(t) => {
                Some(t)
            }
            _ => None,
        }
    }

    /// The tests of the JSON answers of the step and of its checks.
    pub fn expects(&self) -> Vec<&Expect> {
        let mut expects = Vec::new();
        if let Verb::Cli(call)
        | Verb::Wait(WaitFor::Cli(call))
        | Verb::Wait(WaitFor::Server(call)) = &self.verb
        {
            expects.extend(&call.expect);
        }
        for check in &self.checks {
            expects.extend(check.expects());
        }
        expects
    }

    /// The saved values that the step reads in its names.
    pub fn uses(&self) -> Vec<&str> {
        let mut keys = Vec::new();
        if let Some(target) = self.target() {
            target.name.saved_keys(&mut keys);
            if let Some(value) = &target.value {
                value.saved_keys(&mut keys);
            }
            if let Some(unlike) = &target.unlike {
                keys.extend(unlike.keys());
            }
        }
        if let Verb::Select(Selection {
            text: Some(text), ..
        }) = &self.verb
        {
            text.saved_keys(&mut keys);
        }
        keys
    }

    /// The keys that the step saves.
    pub fn saves(&self) -> Vec<&str> {
        let Some(target) = self.target() else {
            return Vec::new();
        };
        if matches!(self.verb, Verb::Gone(_)) {
            return Vec::new();
        }
        target
            .save
            .iter()
            .chain(target.keep.values())
            .map(String::as_str)
            .collect()
    }

    /// The deadline of the wait of the step: its `limit`, or `default`.
    pub fn deadline(&self, default: Duration) -> Duration {
        self.limit.map_or(default, Duration::from_secs)
    }
}

#[cfg(test)]
#[path = "journey_tests.rs"]
mod tests;
