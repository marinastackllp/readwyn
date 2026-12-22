//! The guest role: runs one journey in the VM as the desktop user, against a [`Desktop`].
//! Each step waits for a condition of the tree, the process, or the files, with the
//! deadline of the step. A run ends as [`Verdict::Pass`], [`Verdict::Fail`] (the app is
//! wrong), or [`Verdict::NotRun`] (the machine is wrong), and writes its record.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ryn_ax_probe::Node;
use ryn_text::Texts;

use crate::desktop::{CliAnswer, Desktop};
use crate::device::Device;
use crate::faults::{Injector, Network, NoFault};
use crate::journey::{
    Check, CliCall, Expect, Expected, Fault, Journey, Name, Result, Step, Target, Trigger, Unlike,
    Verb, WaitFor,
};
use crate::record::Record;
use crate::text::{Pattern, number_of, resolve, shown};
use crate::wait::{POLL, START_LIMIT, STEP_LIMIT, until};
use crate::{books, files};

/// The exit status of `readwyn-cli` for an action that the level does not allow
/// (`crates/ryn-cli/src/lib.rs`, `status_of`).
const FORBIDDEN: i32 = 5;

/// The deadline of a whole journey or fault run (`docs/journeys.md`, "Limits").
pub const JOURNEY_LIMIT: Duration = Duration::from_secs(600);

/// The deadline of `host stop` at the end of a run and in [`Desktop::clear`].
pub const HOST_STOP_LIMIT: Duration = Duration::from_secs(30);

/// The time between two reads of the files of the libraries while a fault waits for a
/// write.
const WRITE_POLL: Duration = Duration::from_millis(1);

/// The deadlines of a run: [`Limits::default`] has those of `docs/journeys.md`, "Limits".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub step: Duration,
    pub start: Duration,
    pub journey: Duration,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            step: STEP_LIMIT,
            start: START_LIMIT,
            journey: JOURNEY_LIMIT,
        }
    }
}

/// The saved homes of a run (`crate::home`): the home that the run starts on, and the
/// folder where the run saves the home after its steps.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Homes {
    /// `--home DIR`: a folder of [`crate::home::ARCHIVE`] and [`crate::home::RECORD`].
    pub load: Option<PathBuf>,
    /// `--save-home DIR`.
    pub save: Option<PathBuf>,
}

/// The result of a run (`docs/journeys.md`, "The three results").
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Verdict {
    /// Each step and each check held.
    Pass,
    /// The machine is wrong: the journey says nothing about the app.
    NotRun,
    /// The app is wrong.
    Fail,
}

impl Verdict {
    /// The word of the summary line and of `outcome.txt`.
    pub fn word(self) -> &'static str {
        match self {
            Verdict::Pass => "PASS",
            Verdict::Fail => "FAIL",
            Verdict::NotRun => "NOT RUN",
        }
    }

    /// The exit status of `ryn-journeys`: 0, 1 for a failure, 2 for a run that did not run.
    pub fn exit_status(self) -> u8 {
        match self {
            Verdict::Pass => 0,
            Verdict::Fail => 1,
            Verdict::NotRun => 2,
        }
    }

    /// The verdict of an exit status of the guest: another status is a machine that is
    /// wrong.
    pub fn of_exit_status(status: i32) -> Verdict {
        match status {
            0 => Verdict::Pass,
            1 => Verdict::Fail,
            _ => Verdict::NotRun,
        }
    }

    /// The verdict of a line of `outcome.txt`.
    pub fn of_summary(line: &str) -> Option<Verdict> {
        [Verdict::Pass, Verdict::Fail, Verdict::NotRun]
            .into_iter()
            .find(|v| line.starts_with(&format!("{} ", v.word())))
    }
}

/// The result of one run of a journey.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub verdict: Verdict,
    /// The name of the step that failed or could not run, and why.
    pub failure: Option<(String, String)>,
    pub took: Duration,
}

impl Outcome {
    /// One line: `PASS <id> in <s> s`, or `FAIL <id> at step <name> in <s> s: <reason>`,
    /// or `NOT RUN <id> at step <name> in <s> s: <reason>`. The host reads it from
    /// `outcome.txt`.
    pub fn summary(&self, id: &str, fault: Option<&str>) -> String {
        let id = match fault {
            Some(fault) => format!("{id} with fault {fault}"),
            None => id.to_owned(),
        };
        let seconds = self.took.as_secs_f64();
        let word = self.verdict.word();
        match &self.failure {
            None => format!("{word} {id} in {seconds:.1} s"),
            Some((step, reason)) => {
                format!("{word} {id} at step {step:?} in {seconds:.1} s: {reason}")
            }
        }
    }
}

/// Why a run ends before its end.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Stop {
    /// The app is wrong.
    Fail(String),
    /// The machine is wrong.
    NotRun(String),
}

impl From<String> for Stop {
    fn from(reason: String) -> Stop {
        Stop::Fail(reason)
    }
}

impl From<&str> for Stop {
    fn from(reason: &str) -> Stop {
        Stop::Fail(reason.to_owned())
    }
}

/// A fault that failed fails the run, and a fault that came too late does not run it.
impl From<NoFault> for Stop {
    fn from(no: NoFault) -> Stop {
        match no {
            NoFault::Fail(reason) => Stop::Fail(reason),
            NoFault::Late(reason) => Stop::NotRun(reason),
        }
    }
}

/// A verb or a check of the e-reader says whether the app or the machine is wrong: a
/// `device_sql` that finds other rows fails the journey, and a desktop that does not mount
/// the e-reader does not run it.
impl From<crate::device::Wrong> for Stop {
    fn from(wrong: crate::device::Wrong) -> Stop {
        match wrong {
            crate::device::Wrong::App(reason) => Stop::Fail(reason),
            crate::device::Wrong::Machine(reason) => Stop::NotRun(reason),
        }
    }
}

type Done<T> = std::result::Result<T, Stop>;

/// An error of the machine: the run ends as "not run".
fn machine(reason: String) -> Stop {
    Stop::NotRun(reason)
}

/// Runs `journey`, or its fault run `fault`, from an empty home. The record goes to
/// `record`. `language` is the language of the run: the language of the journey, or the
/// one of `--language`.
pub fn run(
    desktop: &mut dyn Desktop,
    journey: &Journey,
    language: &str,
    fault: Option<&str>,
    record: &mut Record,
    limits: Limits,
    homes: &Homes,
) -> Outcome {
    let start = Instant::now();
    let mut runner = Runner {
        limits,
        homes: homes.clone(),
        loaded: None,
        desktop,
        texts: ryn_text::texts_of(language),
        language: language.to_owned(),
        saved: BTreeMap::new(),
        last_tree: None,
        starts: 0,
        number: 0,
        logs: Vec::new(),
        allowed_alerts: Vec::new(),
        allowed_logs: Vec::new(),
        unexpected: None,
        device: None,
        server: None,
        network: None,
        started: start,
    };
    let result = runner.journey(journey, fault, record);
    if result.is_err() {
        runner.keep_failure(record);
    }
    runner.end();
    let (verdict, failure) = match result {
        Ok(()) => (Verdict::Pass, None),
        Err((step, Stop::Fail(reason))) => (Verdict::Fail, Some((step, reason))),
        Err((step, Stop::NotRun(reason))) => (Verdict::NotRun, Some((step, reason))),
    };
    let outcome = Outcome {
        verdict,
        failure,
        took: start.elapsed(),
    };
    let title = format!(
        "{}{}{}: {} in {:.1} s",
        journey.id,
        if language == journey.language {
            String::new()
        } else {
            format!(" in {language}")
        },
        fault
            .map(|f| format!(" with fault {f}"))
            .unwrap_or_default(),
        verdict.word(),
        outcome.took.as_secs_f64()
    );
    record.finish(&title);
    record.write(
        "outcome.txt",
        &format!("{}\n", outcome.summary(&journey.id, fault)),
    );
    outcome
}

/// `text` with the mount of the connected e-reader in place of each `{device}`.
fn with_device(text: &str, mount: &Path) -> String {
    text.replace("{device}", &mount.display().to_string())
}

struct Runner<'a> {
    limits: Limits,
    homes: Homes,
    /// The record of the saved home that the run started on.
    loaded: Option<crate::home::Saved>,
    desktop: &'a mut dyn Desktop,
    texts: &'static Texts,
    language: String,
    /// The values that steps saved, by their key.
    saved: BTreeMap<String, String>,
    /// The last tree that a step read.
    last_tree: Option<Node>,
    /// The starts of the app so far: each start writes its own log.
    starts: usize,
    /// The number of the last row of `steps.md`.
    number: usize,
    /// Each log of the app, and the bytes of it that the scan of the errors read.
    logs: Vec<(PathBuf, u64)>,
    /// The errors that the steps so far expect.
    allowed_alerts: Vec<Pattern>,
    allowed_logs: Vec<String>,
    /// The first error of the app that no step expects, seen in a tree.
    unexpected: Option<String>,
    device: Option<Device>,
    /// The other computer, for `{server}`, `{server-code}`, and the `server` checks.
    server: Option<crate::server::Server>,
    /// The cut of `cut_network` and `restore_network`.
    network: Option<Network>,
    started: Instant,
}

/// The path of the file `file` of `open_file`: a file of the Downloads folder `downloads`,
/// or the absolute path that a placeholder gave, for example a book on the e-reader
/// (`{device}/Books/A.epub`).
pub fn open_path(downloads: &Path, file: &str) -> PathBuf {
    if Path::new(file).is_absolute() {
        PathBuf::from(file)
    } else {
        downloads.join(file)
    }
}

/// The folder of the volume at `mount` that a condition `device_write` watches: `path`
/// of the volume, or the whole volume.
pub fn device_folder(mount: &Path, path: Option<&str>) -> PathBuf {
    match path {
        Some(path) => mount.join(path),
        None => mount.to_path_buf(),
    }
}

/// A control that a step found.
struct Found {
    id: usize,
    name: String,
    captures: BTreeMap<String, String>,
}

/// Where the fault of a run happens.
struct Planned<'j> {
    name: &'j str,
    fault: &'j Fault,
    /// The index of its step.
    index: usize,
    during: bool,
    injector: Box<dyn Injector>,
}

impl Runner<'_> {
    fn journey(
        &mut self,
        journey: &Journey,
        fault: Option<&str>,
        record: &mut Record,
    ) -> std::result::Result<(), (String, Stop)> {
        let mut planned = self
            .plan(journey, fault)
            .map_err(|e| ("fault".to_owned(), machine(e)))?;
        let prepare = "empty home and books";
        let begin = Instant::now();
        let prepared = self.prepare(journey, planned.as_mut());
        self.row(record, prepare, &prepared, begin);
        prepared.map_err(|e| (prepare.to_owned(), e))?;
        for (index, step) in journey.steps.iter().enumerate() {
            let at = planned.as_mut().filter(|p| p.index == index);
            match at {
                Some(plan) if plan.during => {
                    let label = step.name.clone();
                    let begin = Instant::now();
                    let outcome = self.step_with_fault(step, plan, record);
                    self.row(record, &label, &outcome, begin);
                    outcome.map_err(|e| (label, e))?;
                    return self.recover(journey, plan, record);
                }
                Some(plan) => {
                    self.run_step(step, record)?;
                    let label = format!("fault {}: {:?}", plan.name, plan.fault.kind);
                    let begin = Instant::now();
                    let outcome = plan.injector.inject(self.desktop, None).map_err(Stop::from);
                    self.row(record, &label, &outcome, begin);
                    outcome.map_err(|e| (label, e))?;
                    return self.recover(journey, plan, record);
                }
                None => self.run_step(step, record)?,
            }
        }
        self.final_scan()
            .map_err(|e| ("the errors of the app".to_owned(), e))?;
        if let Some(saved) = self.loaded.take() {
            let name = "the data of the saved home";
            let begin = Instant::now();
            let outcome = self.compare(&saved, record);
            self.row(record, name, &outcome, begin);
            outcome.map_err(|e| (name.to_owned(), e))?;
        }
        if let Some(to) = self.homes.save.clone() {
            let name = "save the home";
            let begin = Instant::now();
            let outcome = self.save_home(&to, record);
            self.row(record, name, &outcome, begin);
            outcome.map_err(|e| (name.to_owned(), e))?;
        }
        Ok(())
    }

    /// The answer of `readwyn-cli` to `args` as JSON. A call that fails is a fault of the
    /// app.
    fn cli_json(&mut self, args: &[String], record: &Record) -> Done<serde_json::Value> {
        let answer = self.cli_answer(args, record, self.limits.step)?;
        if answer.status != 0 {
            return Err(Stop::Fail(format!(
                "readwyn-cli {} ended with status {}: {}",
                args.join(" "),
                answer.status,
                answer.stderr.trim()
            )));
        }
        serde_json::from_str(&answer.stdout)
            .map_err(|e| Stop::Fail(format!("readwyn-cli {}: {e}", args.join(" "))))
    }

    /// The facts of the home now (`crate::home::facts`).
    fn facts(&mut self, record: &Record) -> Done<BTreeMap<String, serde_json::Value>> {
        let mut stop = None;
        let facts = crate::home::facts(&mut |args| {
            self.cli_json(args, record).map_err(|e| {
                let reason = match &e {
                    Stop::Fail(r) | Stop::NotRun(r) => r.clone(),
                };
                stop = Some(e);
                reason
            })
        });
        match (facts, stop) {
            (Ok(facts), _) => Ok(facts),
            (Err(_), Some(stop)) => Err(stop),
            (Err(e), None) => Err(Stop::Fail(e)),
        }
    }

    /// Compares the facts of the new build with the record of the saved home: each fact of
    /// the record holds.
    fn compare(&mut self, saved: &crate::home::Saved, record: &Record) -> Done<String> {
        let now = self.facts(record)?;
        let found = crate::home::differences(&saved.facts, &now);
        if found.is_empty() {
            return Ok(format!(
                "the {} facts of build {} hold",
                saved.facts.len(),
                saved.build
            ));
        }
        record.write("differences.txt", &format!("{}\n", found.join("\n")));
        Err(Stop::Fail(format!(
            "{} facts of build {} differ: {}",
            found.len(),
            saved.build,
            found.iter().take(5).cloned().collect::<Vec<_>>().join("; ")
        )))
    }

    /// Saves the home of the app after the steps into `to` (`crate::home::save`). The
    /// command host stops first: the archive holds no file that it writes.
    fn save_home(&mut self, to: &std::path::Path, record: &Record) -> Done<String> {
        let facts = self.facts(record)?;
        let version = self.cli_json(&["version".to_owned()], record)?;
        let build = version["version"]
            .as_str()
            .ok_or("readwyn-cli version gave no version")?
            .to_owned();
        let stop = ["host".to_owned(), "stop".to_owned()];
        self.cli_answer(&stop, record, HOST_STOP_LIMIT)?;
        let saved = crate::home::Saved {
            build: build.clone(),
            system: std::env::consts::OS.to_owned(),
            date: crate::home::today()?,
            values: self.saved.clone(),
            facts,
        };
        let app = self.desktop.folders().app.clone();
        crate::home::save(&app, &saved, to)?;
        Ok(format!(
            "build {build}: {} facts in {}",
            saved.facts.len(),
            to.display()
        ))
    }

    /// The fault of the run, and its injector.
    fn plan<'j>(
        &self,
        journey: &'j Journey,
        fault: Option<&'j str>,
    ) -> Result<Option<Planned<'j>>> {
        let Some(name) = fault else {
            return Ok(None);
        };
        let fault = journey
            .faults
            .get(name)
            .ok_or_else(|| format!("the journey has no fault {name:?}"))?;
        let (step, during) = match (&fault.after, &fault.during) {
            (Some(step), _) => (step, false),
            (None, Some(step)) => (step, true),
            (None, None) => return Err("the fault names no step".into()),
        };
        let index = journey
            .steps
            .iter()
            .position(|s| &s.name == step)
            .ok_or_else(|| format!("no step {step:?}"))?;
        Ok(Some(Planned {
            name,
            fault,
            index,
            during,
            injector: crate::faults::injector(fault)?,
        }))
    }

    /// The empty home, the parts of the journey, and the books. An error: the machine is
    /// wrong, or a part is not built.
    fn prepare(&mut self, journey: &Journey, planned: Option<&mut Planned<'_>>) -> Done<String> {
        self.desktop.clear().map_err(machine)?;
        let mut on = String::new();
        match (&journey.home, &self.homes.load) {
            // A saved home that cannot be read is a fault: it is never "not run".
            (Some(seed), Some(folder)) => {
                let app = self.desktop.folders().app.clone();
                let saved = crate::home::load(folder, &app, std::env::consts::OS)?;
                if let Some(key) = crate::home::missing(&saved, &seed.values) {
                    return Err(Stop::Fail(format!(
                        "the saved home of build {} has no value {key:?}",
                        saved.build
                    )));
                }
                on = format!("the home of build {}, ", saved.build);
                self.saved.extend(saved.values.clone());
                self.loaded = Some(saved);
            }
            (Some(_), None) => {
                return Err(machine(
                    "the journey starts on a saved home: the guest needs --home DIR".to_owned(),
                ));
            }
            (None, Some(_)) => {
                return Err(machine(
                    "--home is for a journey with a home section".to_owned(),
                ));
            }
            (None, None) => {}
        }
        if let Some(server) = &journey.server {
            self.server = Some(crate::server::start(server).map_err(machine)?);
        }
        if journey
            .steps
            .iter()
            .any(|s| matches!(s.verb, Verb::CutNetwork {}))
        {
            let mut network = Network::new(Vec::new());
            network.prepare(self.desktop).map_err(machine)?;
            self.network = Some(network);
        }
        if let Some(device) = &journey.device {
            self.device = Some(Device::prepare(device, self.desktop).map_err(machine)?);
        }
        let downloads = self.desktop.folders().downloads.clone();
        books::write(&journey.books, &downloads).map_err(machine)?;
        let calibre = match &journey.calibre {
            Some(folder) => {
                let titles = books::write_calibre(&downloads.join(folder)).map_err(machine)?;
                format!(", a calibre library of {} books", titles.len())
            }
            None => String::new(),
        };
        if let Some(plan) = planned {
            plan.injector.prepare(self.desktop).map_err(machine)?;
        }
        Ok(format!("{on}{} books{calibre}", journey.books.len()))
    }

    /// One row of `steps.md`.
    fn row(&mut self, record: &mut Record, name: &str, outcome: &Done<String>, begin: Instant) {
        self.number += 1;
        let outcome = match outcome {
            Ok(detail) => Ok(detail.clone()),
            Err(Stop::Fail(reason)) => Err(reason.clone()),
            Err(Stop::NotRun(reason)) => Err(format!("not run: {reason}")),
        };
        record.step(self.number, name, &outcome, begin.elapsed());
    }

    /// Runs one step with its row, and ends the run if it fails.
    fn run_step(
        &mut self,
        step: &Step,
        record: &mut Record,
    ) -> std::result::Result<(), (String, Stop)> {
        if self.started.elapsed() > self.limits.journey {
            let reason = format!(
                "the journey took more than {} s",
                self.limits.journey.as_secs()
            );
            return Err((step.name.clone(), Stop::Fail(reason)));
        }
        let begin = Instant::now();
        let outcome = self.step(step, record);
        self.row(record, &step.name, &outcome, begin);
        outcome.map(|_| ()).map_err(|e| (step.name.clone(), e))
    }

    /// One step: its verb, the scan of the errors, and its checks.
    fn step(&mut self, step: &Step, record: &Record) -> Done<String> {
        self.allow(step)?;
        let verb = self.verb(step, record);
        let scan = self.scan();
        let detail = match (verb, scan) {
            (_, Err(error)) => return Err(error),
            (verb, Ok(())) => verb?,
        };
        let mut parts: Vec<String> = Vec::new();
        if !detail.is_empty() {
            parts.push(detail);
        }
        for check in &step.checks {
            let seen = self.check(check, record)?;
            if !seen.is_empty() {
                parts.push(seen);
            }
        }
        Ok(parts.join("; "))
    }

    /// The errors that the step expects, from now to the end of the journey.
    fn allow(&mut self, step: &Step) -> Done<()> {
        for expected in &step.errors {
            match expected {
                Expected::Alert(name) => {
                    let pattern = resolve(self.texts, name, &self.saved)?;
                    self.allowed_alerts.push(pattern);
                }
                Expected::Log(text) => self.allowed_logs.push(text.clone()),
            }
        }
        Ok(())
    }

    fn verb(&mut self, step: &Step, record: &Record) -> Done<String> {
        let limit = step.deadline(self.default_limit(&step.verb));
        Ok(match &step.verb {
            Verb::Start {} => self.start(record, limit)?,
            Verb::Quit {} => {
                self.send_quit()?;
                self.wait_end(limit)?
            }
            Verb::Press(target) => {
                let found = self.wait_for(target, limit)?;
                self.desktop.press(found.id)?;
                format!("pressed \"{}\"", found.name)
            }
            Verb::Click(target) => {
                let found = self.wait_for(target, limit)?;
                self.desktop.click(found.id)?;
                format!("clicked \"{}\"", found.name)
            }
            Verb::Focus(target) => {
                let found = self.wait_for(target, limit)?;
                self.desktop.focus(found.id)?;
                self.wait_focus(target, limit)?;
                format!("focused \"{}\"", found.name)
            }
            Verb::Key(keys) => {
                self.send_keys(&keys.keys, keys.times)?;
                String::new()
            }
            Verb::Type { text, clears } => {
                let text = self.fill(text)?;
                self.wait_field_focus(limit)?;
                self.desktop.type_text(&text)?;
                if *clears {
                    self.wait_cleared(&text, limit)?
                } else {
                    self.wait_typed(&text, limit)?
                }
            }
            Verb::Select(selection) => {
                self.send_keys(&selection.keys, selection.times)?;
                self.wait_selection(selection.text.as_ref(), limit)?
            }
            Verb::OpenFile { file } => {
                let path = open_path(&self.desktop.folders().downloads, &self.fill(file)?);
                self.desktop.open_file(&path, limit)?;
                format!("chose {}", path.display())
            }
            Verb::See(target) => {
                let found = self.wait_for(target, limit)?;
                format!("\"{}\"", found.name)
            }
            Verb::Gone(target) => {
                self.wait_gone(target, limit)?;
                String::new()
            }
            Verb::Cli(call) => self.cli(call, record, limit)?,
            Verb::Wait(WaitFor::Cli(cli)) => self.wait_cli(cli, record, limit)?,
            Verb::Wait(wait) => {
                let check = wait.check().ok_or("a wait without a check")?;
                self.wait_check(&check, record, limit)?
            }
            Verb::Connect {} => {
                let device = self.device.as_mut().ok_or("the journey has no device")?;
                device.connect(self.desktop)?
            }
            Verb::Eject {} => {
                let device = self.device.as_mut().ok_or("the journey has no device")?;
                device.eject(self.desktop)?
            }
            Verb::CutNetwork {} => self.network()?.cut().map_err(machine)?,
            Verb::RestoreNetwork {} => self.network()?.restore().map_err(machine)?,
        })
    }

    /// The cut of the network verbs, which `prepare` made.
    fn network(&mut self) -> Done<&mut Network> {
        self.network
            .as_mut()
            .ok_or_else(|| machine("the network verbs without the cut of prepare".into()))
    }

    /// The deadline of a verb without a `limit`.
    fn default_limit(&self, verb: &Verb) -> Duration {
        match verb {
            Verb::Start {} | Verb::Quit {} | Verb::OpenFile { .. } => self.limits.start,
            _ => self.limits.step,
        }
    }

    /// The step of a fault `during` it: the action of its verb, the wait for the trigger,
    /// and the fault. A verb that waits for the app (`quit`, `type`, `select`) only sends
    /// its keys: the fault comes before the end of the wait.
    fn step_with_fault(
        &mut self,
        step: &Step,
        plan: &mut Planned<'_>,
        record: &Record,
    ) -> Done<String> {
        self.allow(step)?;
        let limit = step.deadline(self.default_limit(&step.verb));
        let app = self.desktop.folders().app.clone();
        let mut watch = match &plan.fault.when {
            Some(Trigger::Write { path: Some(path) }) => files::Watch::folder(&app.join(path)),
            Some(Trigger::DeviceWrite { path }) => {
                let device = self.device.as_ref().ok_or("the journey has no device")?;
                let mount = device
                    .mount()
                    .map_err(machine)?
                    .ok_or_else(|| Stop::Fail("the e-reader is not mounted".to_owned()))?;
                files::Watch::folder(&device_folder(&mount, path.as_deref()))
            }
            _ => files::Watch::start(&app),
        };
        let action = match &step.verb {
            Verb::Quit {} => {
                self.send_quit()?;
                "sent the quit".to_owned()
            }
            Verb::Type { text, .. } => {
                let text = self.fill(text)?;
                self.wait_field_focus(limit)?;
                self.desktop.type_text(&text)?;
                "typed".to_owned()
            }
            Verb::Select(selection) => {
                self.send_keys(&selection.keys, selection.times)?;
                "sent the keys".to_owned()
            }
            _ => self.verb(step, record)?,
        };
        let when = plan
            .fault
            .when
            .as_ref()
            .ok_or("a fault during a step has a condition")?;
        // The trigger, and the file whose write it saw.
        let (trigger, written) = match when {
            Trigger::Write { .. } => until(limit, WRITE_POLL, || {
                let changed = watch
                    .changed()
                    .ok_or_else(|| "no file of a library changed".to_owned())?;
                Ok((format!("the write of {}", changed.display()), Some(changed)))
            })?,
            Trigger::DeviceWrite { .. } => until(limit, WRITE_POLL, || {
                let changed = watch
                    .changed()
                    .ok_or_else(|| "no file of the e-reader changed".to_owned())?;
                Ok((
                    format!("the write of {} on the e-reader", changed.display()),
                    Some(changed),
                ))
            })?,
            Trigger::Cli(call) => {
                let args = self.cli_args(call)?;
                let started = Instant::now();
                loop {
                    let answer = self.cli_answer(&args, record, limit)?;
                    match self.answer_holds(&answer, &call.expect) {
                        Ok(seen) => {
                            break (format!("readwyn-cli {}: {seen}", args.join(" ")), None);
                        }
                        Err(reason) if started.elapsed() >= limit => {
                            return Err(Stop::Fail(format!(
                                "after {:.1} s: {reason}",
                                started.elapsed().as_secs_f64()
                            )));
                        }
                        Err(_) => std::thread::sleep(POLL),
                    }
                }
            }
        };
        let injected = plan.injector.inject(self.desktop, written.as_deref())?;
        let action = if action.is_empty() {
            String::new()
        } else {
            format!("{action}; ")
        };
        Ok(format!(
            "{action}fault {} at {trigger}: {injected}",
            plan.name
        ))
    }

    /// The recovery of a fault run (`docs/journeys.md`, "Faults"), the same for each fault:
    ///
    /// 1. The fault ends (`heal`; for example D gives the disk room again).
    /// 2. If the app still runs, the runner quits it and waits for its end.
    /// 3. The runner starts the app and waits for the main window.
    /// 4. The steps of `recover` run: they see the library and the book at the saved place.
    /// 5. The runner quits the app.
    /// 6. The checks of the steps before the fault, the checks of the fault, and the check
    ///    of the files hold.
    fn recover(
        &mut self,
        journey: &Journey,
        plan: &mut Planned<'_>,
        record: &mut Record,
    ) -> std::result::Result<(), (String, Stop)> {
        let name = plan.name;
        self.phase(format!("fault {name}: heal"), record, &mut |r, _| {
            plan.injector.heal(r.desktop).map_err(machine)?;
            Ok(String::new())
        })?;
        if self.desktop.running() {
            self.phase(format!("fault {name}: quit"), record, &mut |r, _| {
                r.send_quit()?;
                r.wait_end(r.limits.start)
            })?;
        }
        self.phase(format!("fault {name}: start"), record, &mut |r, record| {
            r.start(record, r.limits.start)
        })?;
        for step in &plan.fault.recover {
            self.run_step(step, record)?;
        }
        if self.desktop.running() {
            self.phase(format!("fault {name}: quit"), record, &mut |r, _| {
                r.send_quit()?;
                r.wait_end(r.limits.start)
            })?;
        }
        let mut checks: Vec<&Check> = journey.steps[..plan.index]
            .iter()
            .flat_map(|s| &s.checks)
            .collect();
        checks.extend(&plan.fault.checks);
        let files = Check::Files {};
        if !checks.contains(&&files) {
            checks.push(&files);
        }
        for (n, check) in checks.into_iter().enumerate() {
            self.phase(
                format!("fault {name}: check {}", n + 1),
                record,
                &mut |r, record| r.check(check, record),
            )?;
        }
        self.final_scan()
            .map_err(|e| ("the errors of the app".to_owned(), e))
    }

    /// One row of a phase of the recovery, and the end of the run if it fails.
    fn phase(
        &mut self,
        label: String,
        record: &mut Record,
        work: &mut dyn FnMut(&mut Self, &mut Record) -> Done<String>,
    ) -> std::result::Result<(), (String, Stop)> {
        let begin = Instant::now();
        let outcome = work(self, record);
        self.row(record, &label, &outcome, begin);
        outcome.map(|_| ()).map_err(|e| (label, e))
    }

    fn start(&mut self, record: &Record, limit: Duration) -> Done<String> {
        self.starts += 1;
        let log = if self.starts == 1 {
            record.file("app.log")
        } else {
            record.file(&format!("app-{}.log", self.starts))
        };
        // The app of the package that does not start is wrong: the run fails.
        self.desktop.start(&log).map_err(Stop::Fail)?;
        self.logs.push((log, 0));
        // The main window that shows the libraries of the other computer has its own
        // title: "Readwyn, libraries on …".
        let message = |id: &str, args: BTreeMap<String, crate::journey::ArgValue>| {
            Name::Message(crate::journey::MessageName {
                id: id.into(),
                args,
                part: false,
            })
        };
        let any_name = BTreeMap::from([(
            "name".to_owned(),
            crate::journey::ArgValue::Text("*".into()),
        )]);
        let title = resolve(
            self.texts,
            &Name::Any(crate::journey::AnyName {
                any: vec![
                    message("window-title", BTreeMap::new()),
                    message("window-title-remote", any_name),
                ],
            }),
            &self.saved,
        )?;
        let begin = Instant::now();
        until(limit, POLL, || {
            let tree = self.snapshot()?;
            if tree
                .each()
                .iter()
                .any(|n| n.role == "window" && title.matches(&n.name))
            {
                Ok(())
            } else {
                Err("the app shows no main window (a window named \"window-title\" or \"window-title-remote\")".to_owned())
            }
        })?;
        Ok(format!(
            "the main window after {:.1} s",
            begin.elapsed().as_secs_f64()
        ))
    }

    fn send_quit(&mut self) -> Done<()> {
        let spec = format!("{}-q", self.desktop.primary());
        self.desktop.key(&spec)?;
        Ok(())
    }

    fn wait_end(&mut self, limit: Duration) -> Done<String> {
        until(limit, POLL, || {
            if self.desktop.running() {
                Err("the app still runs".to_owned())
            } else {
                Ok(())
            }
        })?;
        Ok(String::new())
    }

    fn send_keys(&mut self, keys: &str, times: u32) -> Done<()> {
        let spec = keys.replace("primary", self.desktop.primary());
        for _ in 0..times {
            self.desktop.key(&spec)?;
        }
        Ok(())
    }

    /// The tree of the app. Each read looks for an error of the app that no step expects.
    fn snapshot(&mut self) -> Result<Node> {
        let tree = self.desktop.snapshot()?;
        if self.unexpected.is_none() {
            self.unexpected = tree
                .each()
                .into_iter()
                .filter(|n| n.role == "alert")
                .find(|n| !self.allowed_alerts.iter().any(|p| p.matches(&n.name)))
                .map(|n| {
                    let name = [&n.name, &n.description]
                        .into_iter()
                        .find(|t| !t.is_empty())
                        .map_or("an alert without a name".to_owned(), |t| format!("{t:?}"));
                    format!("the app shows an error that no step expects: {name}")
                });
        }
        self.last_tree = Some(tree.clone());
        Ok(tree)
    }

    /// The errors of the app since the last scan: an alert in a tree, and a line of a log
    /// at the level `ERROR` or of a panic. Each must be one that a step expects.
    fn scan(&mut self) -> Done<()> {
        if self.desktop.running()
            && let Err(e) = self.snapshot()
        {
            // A tree that the app does not serve is a reason of the next step, not of this
            // scan.
            let _ = e;
        }
        if let Some(error) = self.unexpected.take() {
            return Err(Stop::Fail(error));
        }
        for (path, read) in &mut self.logs {
            let Ok(bytes) = std::fs::read(&*path) else {
                continue;
            };
            let start = usize::try_from(*read)
                .unwrap_or(usize::MAX)
                .min(bytes.len());
            // Only whole lines: the end of a line that the app writes now waits for the next
            // scan.
            let end = bytes[start..]
                .iter()
                .rposition(|b| *b == b'\n')
                .map_or(start, |at| start + at + 1);
            *read = end as u64;
            let text = String::from_utf8_lossy(&bytes[start..end]);
            for line in text.lines() {
                let error = line.starts_with("ERROR ") || line.contains("panicked at");
                if error && !self.allowed_logs.iter().any(|t| line.contains(t.as_str())) {
                    let file = path.file_name().unwrap_or_default().to_string_lossy();
                    return Err(Stop::Fail(format!(
                        "{file} has an error that no step expects: {line}"
                    )));
                }
            }
        }
        Ok(())
    }

    /// The scan at the end of a run: the logs, and no crash report.
    fn final_scan(&mut self) -> Done<()> {
        self.scan()?;
        let reports = self.desktop.folders().app.join("Crash Reports");
        if let Ok(list) = std::fs::read_dir(&reports)
            && let Some(report) = list.flatten().next()
        {
            return Err(Stop::Fail(format!(
                "the app wrote the crash report {}",
                report.file_name().to_string_lossy()
            )));
        }
        Ok(())
    }

    /// The patterns of the name and of the value of a target, and the saved value that the
    /// name must differ from. An unknown message or saved value is an error at once, not
    /// after the deadline.
    fn patterns(&self, target: &Target) -> Result<(Pattern, Option<Pattern>, Differs)> {
        let name = resolve(self.texts, &target.name, &self.saved)?;
        let value = match &target.value {
            Some(value) => Some(resolve(self.texts, value, &self.saved)?),
            None => None,
        };
        let saved = |key: &String| {
            self.saved
                .get(key)
                .cloned()
                .ok_or_else(|| format!("no saved value {key:?}"))
        };
        let unlike = match &target.unlike {
            None => Differs::default(),
            Some(Unlike::Name(key)) => Differs {
                name: Some(saved(key)?),
                holes: Vec::new(),
            },
            Some(Unlike::Holes(holes)) => Differs {
                name: None,
                holes: holes
                    .iter()
                    .map(|(hole, key)| Ok((hole.clone(), saved(key)?)))
                    .collect::<Result<_>>()?,
            },
        };
        Ok((name, value, unlike))
    }

    /// The text of a target for a reason.
    fn describe(&self, target: &Target) -> String {
        let mut text = format!(
            "{} {}",
            target.role,
            shown(self.texts, &target.name, &self.saved)
        );
        if let Some(value) = &target.value {
            text.push_str(&format!(
                " with the value {}",
                shown(self.texts, value, &self.saved)
            ));
        }
        match &target.unlike {
            Some(Unlike::Name(key)) => {
                let value = self.saved.get(key).cloned().unwrap_or_default();
                text.push_str(&format!(" other than \"{value}\" (saved {key:?})"));
            }
            Some(Unlike::Holes(holes)) => {
                for (hole, key) in holes {
                    let value = self.saved.get(key).cloned().unwrap_or_default();
                    text.push_str(&format!(
                        " with {hole} other than \"{value}\" (saved {key:?})"
                    ));
                }
            }
            None => {}
        }
        if let Some(nth) = target.nth {
            text.push_str(&format!(" (match {nth})"));
        }
        text
    }

    fn wait_for(&mut self, target: &Target, limit: Duration) -> Done<Found> {
        let (name, value, unlike) = self.patterns(target)?;
        let described = self.describe(target);
        let found = until(limit, POLL, || {
            let tree = self.snapshot()?;
            find(&tree, target, &name, value.as_ref(), &unlike)
                .map_err(|e| format!("{e}: {described}"))
        })?;
        if let Some(key) = &target.save {
            self.saved.insert(key.clone(), found.name.clone());
        }
        for (hole, key) in &target.keep {
            let text = found
                .captures
                .get(hole)
                .ok_or_else(|| format!("the name {:?} has no hole {hole:?}", found.name))?;
            self.saved.insert(key.clone(), text.clone());
        }
        Ok(found)
    }

    /// Waits until no control of the target is in a tree that the app served whole, with
    /// its main window.
    fn wait_gone(&mut self, target: &Target, limit: Duration) -> Done<()> {
        let (name, value, unlike) = self.patterns(target)?;
        let described = self.describe(target);
        until(limit, POLL, || {
            let tree = self.snapshot()?;
            if !tree.each().iter().any(|n| n.role == "window") {
                return Err("the app shows no window".to_owned());
            }
            let matching = matches(&tree, target, &name, value.as_ref(), &unlike);
            match matching.first() {
                Some(node) => Err(format!("{described} is still there: \"{}\"", node.name)),
                None => Ok(()),
            }
        })?;
        Ok(())
    }

    fn wait_focus(&mut self, target: &Target, limit: Duration) -> Done<()> {
        let (name, value, unlike) = self.patterns(target)?;
        let described = self.describe(target);
        until(limit, POLL, || {
            let tree = self.snapshot()?;
            let matching = matches(&tree, target, &name, value.as_ref(), &unlike);
            if matching.iter().any(|n| n.focused) {
                Ok(())
            } else {
                Err(format!("{described} has no focus"))
            }
        })?;
        Ok(())
    }

    /// Waits until the control that has the focus holds the typed text in its value.
    /// Waits until a text field has the focus, as a user waits for the caret before typing.
    /// A press goes over the accessibility bus, and the keys go over the keyboard: the app
    /// can take the keys before it handles the press, and the keys then reach another
    /// control (on Linux, the page turned at each space of the text).
    fn wait_field_focus(&mut self, limit: Duration) -> Done<()> {
        until(limit, POLL, || {
            let tree = self.snapshot()?;
            match tree.each().into_iter().find(|n| n.focused) {
                Some(n) if n.role == "textfield" => Ok(()),
                Some(n) => Err(format!(
                    "no text field has the focus: {} {:?} has it",
                    n.role, n.name
                )),
                None => Err("no control has the focus".to_owned()),
            }
        })?;
        Ok(())
    }

    fn wait_typed(&mut self, text: &str, limit: Duration) -> Done<String> {
        let value = until(limit, POLL, || {
            let tree = self.snapshot()?;
            let focused = tree
                .each()
                .into_iter()
                .find(|n| n.focused)
                .map(|n| n.value.clone())
                .ok_or("no control has the focus")?;
            if focused.contains(text) {
                Ok(focused)
            } else {
                Err(format!(
                    "the control that has the focus has the value {focused:?}, without {text:?}"
                ))
            }
        })?;
        Ok(format!("the value {value:?}"))
    }

    /// Waits until no control holds `text` in its name or its value: the app took the text,
    /// as the field of a pairing code does after its sixth digit.
    fn wait_cleared(&mut self, text: &str, limit: Duration) -> Done<String> {
        until(limit, POLL, || {
            let tree = self.snapshot()?;
            match tree
                .each()
                .into_iter()
                .find(|n| n.value.contains(text) || n.name.contains(text))
            {
                Some(node) => Err(format!("the {} {:?} holds {text:?}", node.role, node.name)),
                None => Ok(()),
            }
        })?;
        Ok("the app took the text".to_owned())
    }

    /// Waits until the control that has the focus has a selection, which matches `text` if
    /// it is given.
    fn wait_selection(&mut self, text: Option<&Name>, limit: Duration) -> Done<String> {
        let pattern = match text {
            Some(name) => Some(resolve(self.texts, name, &self.saved)?),
            None => None,
        };
        let wanted = text.map(|t| shown(self.texts, t, &self.saved));
        let selected = until(limit, POLL, || {
            let tree = self.snapshot()?;
            let id = tree
                .each()
                .into_iter()
                .find(|n| n.focused)
                .map(|n| n.id)
                .ok_or("no control has the focus")?;
            let selected = self.desktop.selected_text(id)?;
            match (&pattern, &wanted) {
                _ if selected.is_empty() => Err("no text is selected".to_owned()),
                (Some(p), Some(w)) if !p.matches(&selected) => {
                    Err(format!("the selection is {selected:?}, not {w}"))
                }
                _ => Ok(selected),
            }
        })?;
        Ok(format!("selected {selected:?}"))
    }

    /// The arguments of a call, with its placeholders.
    fn cli_args(&self, call: &CliCall) -> Done<Vec<String>> {
        call.args.iter().map(|a| self.fill(a)).collect()
    }

    /// `text` with its placeholders: `{downloads}`, `{device}` (the mount of the connected
    /// e-reader), `{server}`, and `{server-code}` (a new pairing code at each use).
    fn fill(&self, text: &str) -> Done<String> {
        let downloads = self.desktop.folders().downloads.display().to_string();
        let mut filled = text.replace("{downloads}", &downloads);
        if filled.contains("{device}") {
            let device = self.device.as_ref().ok_or("the journey has no device")?;
            let mount = device
                .mount()
                .map_err(machine)?
                .ok_or_else(|| Stop::Fail("the e-reader is not mounted".to_owned()))?;
            filled = with_device(&filled, &mount);
        }
        for key in ["{server}", "{server-code}"] {
            if !filled.contains(key) {
                continue;
            }
            let server = self
                .server
                .as_ref()
                .ok_or_else(|| machine(format!("{key} without the other computer")))?;
            let value = match key {
                "{server}" => server.address().to_owned(),
                _ => server.code().map_err(machine)?,
            };
            filled = filled.replace(key, &value);
        }
        Ok(filled)
    }

    /// Runs `readwyn-cli` and writes the call into `cli.txt`. A program that does not
    /// answer by `limit` fails the step: the app hangs.
    fn cli_answer(&mut self, args: &[String], record: &Record, limit: Duration) -> Done<CliAnswer> {
        // A `readwyn-cli` of the package that does not start is wrong: the run fails.
        let answer = self.desktop.cli(args, limit).map_err(Stop::Fail)?;
        let log = format!(
            "$ readwyn-cli {}\nstatus {}{}\n{}\n{}\n",
            args.join(" "),
            answer.status,
            if answer.timed_out {
                " (killed at the deadline)"
            } else {
                ""
            },
            answer.stdout.trim_end(),
            answer.stderr.trim_end()
        );
        append(record, "cli.txt", &log);
        if answer.timed_out {
            return Err(Stop::Fail(format!(
                "readwyn-cli {} gave no answer in {} s",
                args.join(" "),
                limit.as_secs()
            )));
        }
        Ok(answer)
    }

    fn answer_holds(&self, answer: &CliAnswer, expects: &[Expect]) -> Result<String> {
        expect(answer, expects, &self.saved, &self.language)
    }

    fn cli(&mut self, call: &CliCall, record: &Record, limit: Duration) -> Done<String> {
        let args = self.cli_args(call)?;
        let answer = self.cli_answer(&args, record, limit)?;
        Ok(self.answer_holds(&answer, &call.expect)?)
    }

    /// Runs `check` until it holds, each [`POLL`], for at most `limit`. A check that the
    /// machine cannot run ends the wait at once.
    fn wait_check(&mut self, check: &Check, record: &Record, limit: Duration) -> Done<String> {
        let started = Instant::now();
        loop {
            match self.check(check, record) {
                Ok(seen) => return Ok(seen),
                Err(Stop::Fail(reason)) if started.elapsed() >= limit => {
                    return Err(Stop::Fail(format!(
                        "after {:.1} s: {reason}",
                        started.elapsed().as_secs_f64()
                    )));
                }
                Err(Stop::Fail(_)) => std::thread::sleep(POLL),
                Err(stop) => return Err(stop),
            }
        }
    }

    /// Runs `readwyn-cli` until its answer holds, each [`POLL`], for at most `limit`.
    fn wait_cli(&mut self, call: &CliCall, record: &Record, limit: Duration) -> Done<String> {
        let args = self.cli_args(call)?;
        let started = Instant::now();
        loop {
            let left = limit.saturating_sub(started.elapsed()).max(POLL);
            let answer = self.cli_answer(&args, record, left)?;
            match self.answer_holds(&answer, &call.expect) {
                Ok(seen) => return Ok(seen),
                Err(reason) if started.elapsed() >= limit => {
                    return Err(Stop::Fail(format!(
                        "after {:.1} s: {reason}",
                        started.elapsed().as_secs_f64()
                    )));
                }
                Err(_) => std::thread::sleep(POLL),
            }
        }
    }

    fn check(&mut self, check: &Check, record: &Record) -> Done<String> {
        match check {
            Check::Cli(call) => self.cli(call, record, self.limits.step),
            Check::Files {} => {
                let report = files::check(&self.desktop.folders().app)?;
                append(record, "files.txt", &format!("{report:?}\n"));
                if !report.faults.is_empty() {
                    return Err(Stop::Fail(format!(
                        "the files: {}",
                        report.faults.join("; ")
                    )));
                }
                let args = vec!["library".to_owned(), "check".to_owned()];
                let answer = self.cli_answer(&args, record, self.limits.start)?;
                let library = match self.answer_holds(&answer, &[]) {
                    Ok(_) => String::new(),
                    // The current library is on the other computer, and the level of this
                    // computer there is below Admin: the other computer checks its own
                    // files. The files of the app folder are checked above.
                    Err(_)
                        if self
                            .server
                            .as_ref()
                            .is_some_and(crate::server::Server::below_admin)
                            && answer.status == FORBIDDEN =>
                    {
                        "; library check: refused by the other computer at this level".to_owned()
                    }
                    Err(reason) => return Err(Stop::Fail(reason)),
                };
                Ok(format!(
                    "{} log segments, {} records, {} blobs{library}",
                    report.segments, report.records, report.blobs
                ))
            }
            Check::File { path, expect } => {
                let file = self.desktop.folders().app.join(path);
                let text = std::fs::read_to_string(&file)
                    .map_err(|e| format!("{}: {e}", file.display()))?;
                append(record, "files.txt", &format!("{path}:\n{text}\n"));
                let json: serde_json::Value =
                    serde_json::from_str(&text).map_err(|e| format!("{path} is no JSON: {e}"))?;
                Ok(format!(
                    "{path}: {}",
                    holds(&json, expect, &self.saved, &self.language)?
                ))
            }
            Check::DeviceSql { sql, expect } => {
                let device = self.device.as_mut().ok_or("the journey has no device")?;
                Ok(device.check_sql(sql, expect)?)
            }
            Check::Server(call) => {
                let server = self.server.as_ref().ok_or("the journey has no server")?;
                let line = format!("$ ryn-check {}\n", call.args.join(" "));
                let (answer, json) = server.check(&call.args).inspect_err(|e| {
                    append(record, "server.txt", &format!("{line}{e}\n"));
                })?;
                append(record, "server.txt", &format!("{line}{answer}"));
                Ok(format!(
                    "ryn-check {}: {}",
                    call.args.join(" "),
                    holds(&json, &call.expect, &self.saved, &self.language)?
                ))
            }
            Check::QueueEmpty {} => {
                let offline = self.desktop.folders().app.join("Offline");
                let queues = files::queues(&offline)?;
                append(record, "files.txt", &format!("{queues:?}\n"));
                let waiting: Vec<String> = queues
                    .iter()
                    .filter(|(_, lines)| *lines > 0)
                    .map(|(path, lines)| format!("{} has {lines} lines", path.display()))
                    .collect();
                if waiting.is_empty() {
                    Ok(format!("{} queues, each empty", queues.len()))
                } else {
                    Err(Stop::Fail(format!(
                        "changes wait for the other computer: {}",
                        waiting.join("; ")
                    )))
                }
            }
        }
    }

    /// The files of a failure: the tree, the screen, and the logs of the app folder.
    fn keep_failure(&mut self, record: &Record) {
        let tree = if self.desktop.running() {
            self.snapshot().ok().or_else(|| self.last_tree.clone())
        } else {
            self.last_tree.clone()
        };
        let text = match tree {
            Some(tree) => tree.render(),
            None => "no tree: the app did not serve one\n".to_owned(),
        };
        record.write("tree.txt", &text);
        if let Err(e) = self.desktop.screenshot(&record.file("screen.png")) {
            record.write("screen.txt", &format!("no screenshot: {e}\n"));
        }
        let app = self.desktop.folders().app.clone();
        record.copy(&app.join("cli-host.log"), "cli-host.log");
        record.copy(&app.join("settings.json"), "settings.json");
        record.copy(&app.join("Crash Reports"), "crash-reports");
    }

    /// Ends the app if it still runs, stops the command host, and gives the system back.
    fn end(&mut self) {
        if self.desktop.running() {
            let _ = self.desktop.kill();
            let _ = until(self.limits.step, POLL, || {
                if self.desktop.running() {
                    Err(String::new())
                } else {
                    Ok(())
                }
            });
        }
        let stop = ["host".to_owned(), "stop".to_owned()];
        let _ = self.desktop.cli(&stop, HOST_STOP_LIMIT);
        self.desktop.finish();
    }
}

/// The saved values that a control differs from (`unlike` of a target).
#[derive(Debug, Default)]
struct Differs {
    name: Option<String>,
    /// The argument of a hole and the text that the hole does not have.
    holes: Vec<(String, String)>,
}

impl Differs {
    /// True if the control named `text`, which matches `pattern`, differs from each value.
    fn holds(&self, pattern: &Pattern, text: &str) -> bool {
        if self.name.as_deref() == Some(text) {
            return false;
        }
        if self.holes.is_empty() {
            return true;
        }
        let captures = pattern.captures(text).unwrap_or_default();
        self.holes
            .iter()
            .all(|(hole, old)| captures.get(hole).is_some_and(|now| now != old))
    }
}

/// The controls of `tree` that `target` names, in the order of a screen reader.
fn matches<'t>(
    tree: &'t Node,
    target: &Target,
    name: &Pattern,
    value: Option<&Pattern>,
    unlike: &Differs,
) -> Vec<&'t Node> {
    tree.each()
        .into_iter()
        .filter(|node| {
            node.role == target.role
                && name.matches(&node.name)
                && value.is_none_or(|p| p.matches(&node.value))
                && unlike.holds(name, &node.name)
        })
        .collect()
}

/// The one control of `tree` that `target` names: the `nth` match, or the only one. Two
/// matches without `nth` are no control: the target is not clear.
fn find(
    tree: &Node,
    target: &Target,
    name: &Pattern,
    value: Option<&Pattern>,
    unlike: &Differs,
) -> Result<Found> {
    let matching = matches(tree, target, name, value, unlike);
    let node = match (target.nth, matching.as_slice()) {
        (_, []) => return Err("no control".to_owned()),
        (None, [one]) => *one,
        (None, [first, second, ..]) => {
            return Err(format!(
                "{} controls match, \"{}\" and \"{}\" (give nth)",
                matching.len(),
                first.name,
                second.name
            ));
        }
        (Some(nth), all) => *all
            .get(nth - 1)
            .ok_or_else(|| format!("only {} controls match", all.len()))?,
    };
    Ok(Found {
        id: node.id,
        name: node.name.clone(),
        captures: name.captures(&node.name).unwrap_or_default(),
    })
}

/// Checks the answer of `readwyn-cli`: the exit status 0 and each expected value.
pub fn expect(
    answer: &CliAnswer,
    expects: &[Expect],
    saved: &BTreeMap<String, String>,
    language: &str,
) -> Result<String> {
    if answer.status != 0 {
        let last = answer.stderr.lines().last().unwrap_or_default();
        return Err(format!(
            "readwyn-cli ended with status {}: {last}",
            answer.status
        ));
    }
    if expects.is_empty() {
        return Ok(String::new());
    }
    let json: serde_json::Value = serde_json::from_str(answer.stdout.trim())
        .map_err(|e| format!("the answer of readwyn-cli is no JSON: {e}"))?;
    holds(&json, expects, saved, language)
}

/// Checks each expected value of `json`.
pub fn holds(
    json: &serde_json::Value,
    expects: &[Expect],
    saved: &BTreeMap<String, String>,
    language: &str,
) -> Result<String> {
    let mut seen = Vec::new();
    for e in expects {
        let value = json.pointer(&e.pointer);
        let shown = value.map_or("nothing".to_owned(), ToString::to_string);
        let (holds, wanted) = if let Some(wanted) = &e.equals {
            (value == Some(wanted), format!("not {wanted}"))
        } else if let Some(limit) = e.above {
            let holds = value
                .and_then(serde_json::Value::as_f64)
                .is_some_and(|v| v > limit);
            (holds, format!("not above {limit}"))
        } else if let Some(present) = e.present {
            let there = value.is_some_and(|v| !v.is_null());
            let wanted = if present { "not there" } else { "there" };
            (there == present, wanted.to_owned())
        } else if let Some(key) = &e.equals_saved {
            let text = saved
                .get(key)
                .ok_or_else(|| format!("no saved value {key:?}"))?;
            (
                equals_saved(value, text, language),
                format!("not \"{text}\" (saved {key:?})"),
            )
        } else {
            (false, "no test".to_owned())
        };
        if !holds {
            return Err(format!("{} is {shown}, {wanted}", e.pointer));
        }
        seen.push(format!("{} = {shown}", e.pointer));
    }
    Ok(seen.join(", "))
}

/// True if a JSON value is the text that a step saved: the same number as the language
/// writes it ("1.204" is 1204 in German), or the same text.
fn equals_saved(value: Option<&serde_json::Value>, text: &str, language: &str) -> bool {
    match value {
        Some(serde_json::Value::Number(n)) => match (n.as_f64(), number_of(text, language)) {
            (Some(n), Some(saved)) => (n - saved).abs() < 1e-9,
            _ => false,
        },
        Some(serde_json::Value::String(s)) => s == text,
        _ => false,
    }
}

fn append(record: &Record, name: &str, text: &str) {
    use std::io::Write;
    let path = record.file(name);
    let written = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .and_then(|mut f| f.write_all(text.as_bytes()));
    if let Err(e) = written {
        eprintln!("{}: {e}", path.display());
    }
}

#[cfg(test)]
#[path = "guest_tests.rs"]
mod tests;
