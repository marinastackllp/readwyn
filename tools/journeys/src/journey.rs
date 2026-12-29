use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

use serde::Deserialize;
use serde::de::{Error, MapAccess, SeqAccess, Visitor};

pub type Result<T> = std::result::Result<T, String>;

pub const LONGEST_STEP: u64 = 300;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Journey {
    pub id: String,
    pub about: String,
    #[serde(default = "english")]
    pub language: String,
    #[serde(default)]
    pub books: Vec<Book>,
    #[serde(default)]
    pub calibre: Option<String>,
    #[serde(default)]
    pub device: Option<crate::device::Section>,
    #[serde(default)]
    pub server: Option<crate::server::Section>,
    /// The app is a check build then: only this build takes the address of another book list.
    #[serde(default)]
    pub book_source: Option<crate::book_source::Section>,
    #[serde(default)]
    pub home: Option<crate::home::Seed>,
    pub steps: Vec<Step>,
    #[serde(default)]
    pub faults: BTreeMap<String, Fault>,
}

fn english() -> String {
    "en".to_owned()
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Book {
    pub file: String,
    #[serde(default)]
    pub format: BookFormat,
    #[serde(default)]
    pub copy_of: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    /// The chapters of prose, or the pages of a comic.
    #[serde(default = "eight")]
    pub chapters: usize,
    #[serde(default = "twenty")]
    pub paragraphs: usize,
    #[serde(default)]
    pub headings: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BookFormat {
    #[default]
    Epub,
    Kepub,
    Mobi,
    Pdf,
    Cbz,
    Broken,
}

fn eight() -> usize {
    8
}

fn twenty() -> usize {
    20
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(try_from = "serde_json::Map<String, serde_json::Value>")]
pub struct Step {
    pub name: String,
    pub verb: Verb,
    pub checks: Vec<Check>,
    pub errors: Vec<Expected>,
    /// In seconds.
    pub limit: Option<u64>,
}

impl TryFrom<serde_json::Map<String, serde_json::Value>> for Step {
    type Error = String;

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

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Verb {
    Start {},
    Quit {},
    Press(Target),
    Click(Target),
    Focus(Target),
    /// `primary` in the keys is Ctrl on Linux and ⌘ on macOS.
    Key(Keys),
    Type {
        text: String,
        #[serde(default)]
        clears: bool,
    },
    Select(Selection),
    OpenFile {
        file: String,
    },
    See(Target),
    Gone(Target),
    Cli(CliCall),
    Wait(WaitFor),
    Connect {},
    Eject {},
    CutNetwork {},
    RestoreNetwork {},
    BookServer(crate::book_source::Order),
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum WaitFor {
    Cli(CliCall),
    Server(CliCall),
    /// A start shows the waiting changes only after the first check of the connection, so a `gone`
    /// of their notice does not prove the end of the flush.
    QueueEmpty {},
}

impl WaitFor {
    pub fn check(&self) -> Option<Check> {
        match self {
            WaitFor::Cli(_) => None,
            WaitFor::Server(call) => Some(Check::Server(call.clone())),
            WaitFor::QueueEmpty {} => Some(Check::QueueEmpty {}),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    pub role: String,
    pub name: Name,
    #[serde(default)]
    pub value: Option<Name>,
    #[serde(default)]
    pub unlike: Option<Unlike>,
    #[serde(default)]
    pub save: Option<String>,
    #[serde(default)]
    pub keep: BTreeMap<String, String>,
    #[serde(default)]
    pub nth: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Unlike {
    Name(String),
    Holes(BTreeMap<String, String>),
}

impl Unlike {
    pub fn keys(&self) -> Vec<&str> {
        match self {
            Unlike::Name(key) => vec![key.as_str()],
            Unlike::Holes(holes) => holes.values().map(String::as_str).collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Name {
    Message(MessageName),
    Text(TextName),
    Saved(SavedName),
    Any(AnyName),
    Keys(KeysName),
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MessageName {
    pub id: String,
    /// `#` stands for a number, `*` for any text.
    #[serde(default)]
    pub args: BTreeMap<String, ArgValue>,
    #[serde(default)]
    pub part: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum ArgValue {
    Text(String),
    Name(Box<Name>),
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeysName {
    /// The shortcut as macOS writes it.
    pub keys: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextName {
    pub text: String,
    #[serde(default)]
    pub part: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnyName {
    pub any: Vec<Name>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedName {
    pub saved: String,
    #[serde(default)]
    pub part: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Keys {
    pub keys: String,
    #[serde(default = "one")]
    pub times: u32,
}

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

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CliCall {
    pub args: Vec<String>,
    #[serde(default)]
    pub expect: Vec<Expect>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expect {
    pub pointer: String,
    /// Not `null`: use `present`.
    #[serde(default)]
    pub equals: Option<serde_json::Value>,
    #[serde(default)]
    pub above: Option<f64>,
    #[serde(default)]
    pub present: Option<bool>,
    #[serde(default)]
    pub equals_saved: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Check {
    Cli(CliCall),
    Files {},
    File {
        path: String,
        expect: Vec<Expect>,
    },
    DeviceSql {
        sql: String,
        expect: serde_json::Value,
    },
    Server(CliCall),
    QueueEmpty {},
    BookSource(crate::book_source::Holds),
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Expected {
    Alert(Name),
    Log(String),
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fault {
    pub kind: FaultKind,
    #[serde(default)]
    pub after: Option<String>,
    #[serde(default)]
    pub during: Option<String>,
    #[serde(default)]
    pub when: Option<Trigger>,
    #[serde(default)]
    pub recover: Vec<Step>,
    #[serde(default)]
    pub checks: Vec<Check>,
    #[serde(default)]
    pub message: Option<Messages>,
}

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

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Trigger {
    Write {
        #[serde(default)]
        path: Option<String>,
    },
    Cli(CliCall),
    DeviceWrite {
        #[serde(default)]
        path: Option<String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum FaultKind {
    /// The app is killed.
    K,
    /// The e-reader goes away.
    E,
    /// The disk is full.
    D,
    /// The network ends.
    N,
}

/// `serde_json::Map` and `BTreeMap` keep only the last value of a repeated key, without an error.
struct UniqueKeys;

impl<'de> Deserialize<'de> for UniqueKeys {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<UniqueKeys, D::Error> {
        deserializer.deserialize_any(UniqueKeys)
    }
}

impl<'de> Visitor<'de> for UniqueKeys {
    type Value = UniqueKeys;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("any value")
    }

    fn visit_bool<E: Error>(self, _: bool) -> std::result::Result<UniqueKeys, E> {
        Ok(UniqueKeys)
    }

    fn visit_i64<E: Error>(self, _: i64) -> std::result::Result<UniqueKeys, E> {
        Ok(UniqueKeys)
    }

    fn visit_u64<E: Error>(self, _: u64) -> std::result::Result<UniqueKeys, E> {
        Ok(UniqueKeys)
    }

    fn visit_f64<E: Error>(self, _: f64) -> std::result::Result<UniqueKeys, E> {
        Ok(UniqueKeys)
    }

    fn visit_str<E: Error>(self, _: &str) -> std::result::Result<UniqueKeys, E> {
        Ok(UniqueKeys)
    }

    fn visit_unit<E: Error>(self) -> std::result::Result<UniqueKeys, E> {
        Ok(UniqueKeys)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> std::result::Result<UniqueKeys, A::Error> {
        while seq.next_element::<UniqueKeys>()?.is_some() {}
        Ok(UniqueKeys)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> std::result::Result<UniqueKeys, A::Error> {
        let mut keys = BTreeSet::new();
        while let Some(key) = map.next_key::<String>()? {
            map.next_value::<UniqueKeys>()?;
            if keys.contains(&key) {
                return Err(A::Error::custom(format!("the key {key:?} is there twice")));
            }
            keys.insert(key);
        }
        Ok(UniqueKeys)
    }
}

#[derive(Default)]
struct Context<'a> {
    names: BTreeSet<&'a str>,
    saved: BTreeSet<&'a str>,
    seen: Vec<(&'a str, &'a Name)>,
    cut: bool,
    connected: bool,
}

impl Verb {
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
    pub fn saved_home(&self) -> Option<&crate::home::Listed> {
        self.home.as_ref().and_then(|home| home.saved.as_ref())
    }

    pub fn run_id(&self) -> String {
        match self.saved_home() {
            Some(saved) => format!("{}-{}", self.id, saved.build),
            None => self.id.clone(),
        }
    }

    pub fn read(path: &Path) -> Result<Journey> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Journey::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn parse(text: &str) -> Result<Journey> {
        serde_json::from_str::<UniqueKeys>(text).map_err(|e| e.to_string())?;
        let mut value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        crate::book_source::expand(&mut value)?;
        let journey: Journey = serde_json::from_value(value).map_err(|e| e.to_string())?;
        journey.validate()?;
        Ok(journey)
    }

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
        if let Some(source) = &self.book_source {
            crate::book_source::validate(source)?;
        }
        if let Some(home) = &self.home {
            crate::home::validate(home)?;
        }
        let mut context = self.start_context();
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

    fn start_context(&self) -> Context<'_> {
        let values = self.home.iter().flat_map(|home| &home.values);
        Context {
            saved: values.map(String::as_str).collect(),
            ..Context::default()
        }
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
            Verb::BookServer(order) => {
                let source = self.source_section().map_err(at)?;
                crate::book_source::validate_order(source, order).map_err(at)?;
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

    fn source_section(&self) -> Result<&crate::book_source::Section> {
        self.book_source
            .as_ref()
            .ok_or_else(|| "it needs a book_source section".to_owned())
    }

    fn validate_call(&self, call: &CliCall) -> Result<()> {
        call.args
            .iter()
            .try_for_each(|a| self.validate_placeholders(a))?;
        call.expect.iter().try_for_each(validate_expect)
    }

    fn validate_placeholders(&self, text: &str) -> Result<()> {
        if text.contains("{server}") && self.server.is_none() {
            return Err("{server} needs a server section".into());
        }
        if text.contains("{server-code}") && self.server.as_ref().is_none_or(|s| s.code.is_none()) {
            return Err("{server-code} needs the code of the server section".into());
        }
        Ok(())
    }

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
            Check::BookSource(holds) => crate::book_source::validate_order(
                self.source_section()?,
                &crate::book_source::Order::Publish(holds.books),
            ),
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
        let mut context = self.start_context();
        let mut open = false;
        let mut before = false;
        let mut connected_before = false;
        for s in &self.steps[..=index] {
            before = open;
            connected_before = context.connected;
            open = self.validate_step(s, open, &mut context)?;
        }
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

    pub fn saved_keys<'a>(&'a self, keys: &mut Vec<&'a str>) {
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
    pub fn expects(&self) -> Vec<&Expect> {
        match self {
            Check::Cli(call) | Check::Server(call) => call.expect.iter().collect(),
            Check::File { expect, .. } => expect.iter().collect(),
            Check::Files {}
            | Check::DeviceSql { .. }
            | Check::QueueEmpty {}
            | Check::BookSource(_) => Vec::new(),
        }
    }
}

impl Step {
    pub fn target(&self) -> Option<&Target> {
        match &self.verb {
            Verb::Press(t) | Verb::Click(t) | Verb::Focus(t) | Verb::See(t) | Verb::Gone(t) => {
                Some(t)
            }
            _ => None,
        }
    }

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

    pub fn deadline(&self, default: Duration) -> Duration {
        self.limit.map_or(default, Duration::from_secs)
    }
}

#[cfg(test)]
#[path = "journey_tests.rs"]
mod tests;
