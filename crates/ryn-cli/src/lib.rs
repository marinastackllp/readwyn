//! `readwyn-cli`: the command-line program of the Readwyn app.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

mod args;
mod background;
mod books;
mod comics;
mod commands;
mod complete;
mod details;
mod devices;
mod extras;
mod health;
pub mod host;
mod json;
mod lists;
mod markdown;
mod other;
mod reading;
mod remote;
mod smart;
mod user_files;

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ryn_api::calls::Backend;
use ryn_api::fault::Fault;
use ryn_api::{ApiError, ApiResult, ErrorKind};
use ryn_client::{Agent, Client, Host, Identity};
use ryn_core::Core;
use serde_json::Value;

pub use background::StartCommand;
pub use commands::{COMMANDS, Command, Opt};

pub const PROGRAM: &str = "readwyn-cli";

pub use host::Holder;

pub type Show = Box<dyn Fn(&[String]) -> ApiResult<()>>;

#[derive(Default)]
pub struct Env {
    pub library: Option<String>,
    /// The standard output is a terminal.
    pub pretty: bool,
    pub holder: Holder,
    pub show: Option<Show>,
    pub progress: bool,
    pub input: Option<String>,
    pub stop_host: Option<StopHost>,
    /// The files of `book add` whose names are not Unicode: the JSON of a call cannot carry them.
    pub refused_files: Vec<(PathBuf, String)>,
    /// `None`: a command does each work in its own process.
    pub start: Option<StartCommand>,
}

pub type StopHost = Box<dyn Fn() -> ApiResult<Option<u32>>>;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CliError {
    kind: &'static str,
    message: String,
}

impl CliError {
    pub(crate) fn usage(message: impl Into<String>) -> CliError {
        CliError {
            kind: "usage",
            message: message.into(),
        }
    }

    pub(crate) fn not_found(message: impl Into<String>) -> CliError {
        CliError {
            kind: "not-found",
            message: message.into(),
        }
    }

    pub(crate) fn timeout(message: impl Into<String>) -> CliError {
        CliError {
            kind: "timeout",
            message: message.into(),
        }
    }

    fn status(&self) -> i32 {
        status_of(self.kind)
    }
}

pub(crate) const KINDS: &[&str] = &[
    "usage",
    "not-found",
    "invalid",
    "io",
    "network",
    "not-connected",
    "forbidden",
    "timeout",
    "other",
];

pub(crate) fn status_of(kind: &str) -> i32 {
    match kind {
        "usage" => 2,
        "not-found" => 3,
        "network" | "not-connected" => 4,
        "forbidden" => 5,
        "timeout" => 6,
        _ => 1,
    }
}

impl From<ApiError> for CliError {
    fn from(error: ApiError) -> CliError {
        let kind = match error.kind {
            ErrorKind::NotFound => "not-found",
            ErrorKind::Invalid => "invalid",
            ErrorKind::Io => "io",
            ErrorKind::Network => "network",
            ErrorKind::NotConnected => "not-connected",
            ErrorKind::Forbidden => "forbidden",
            ErrorKind::Other => "other",
        };
        CliError {
            kind,
            message: error.message,
        }
    }
}

pub(crate) type CliResult<T> = Result<T, CliError>;

/// The client answers some reads with an empty value while the other computer cannot be reached.
pub(crate) fn reached<T>(api: &dyn Backend, answer: ApiResult<T>) -> CliResult<T> {
    let answer = answer?;
    let connection = api.connection()?;
    if !connection.is_unreachable() {
        return Ok(answer);
    }
    let lost = || Fault::NetworkLost.message();
    let message = connection.message.unwrap_or_else(lost);
    Err(ApiError::new(ErrorKind::Network, message).into())
}

pub(crate) enum Output {
    Json(Value),
    Text(String),
    /// Each pointer (RFC 6901) names an array whose items `--fields` narrows and `--jsonl` prints.
    /// `""` is the value itself.
    List(Value, &'static [&'static str]),
    OnlyCopy(Value),
    Bytes(Vec<u8>),
}

pub fn wanted(args: &[OsString]) -> bool {
    let program = args.first().map(|program| program.to_string_lossy());
    let named = program
        .as_deref()
        .and_then(|program| program.rsplit(['/', '\\']).next())
        .and_then(|name| Path::new(name).file_stem())
        .is_some_and(|stem| stem.eq_ignore_ascii_case(PROGRAM));
    named || args.get(1).is_some_and(|arg| arg == "--cli")
}

fn command_args(args: Vec<OsString>) -> Vec<OsString> {
    let mut rest: Vec<OsString> = args.into_iter().skip(1).collect();
    if rest.first().is_some_and(|arg| arg == "--cli") {
        rest.remove(0);
    }
    rest
}

type RefusedFiles = Vec<(PathBuf, String)>;

fn text_args(args: Vec<OsString>) -> CliResult<(Vec<String>, RefusedFiles)> {
    let mut texts: Vec<String> = Vec::new();
    let mut refused = Vec::new();
    for arg in args {
        let raw = match arg.into_string() {
            Ok(text) => {
                texts.push(text);
                continue;
            }
            Err(raw) => raw,
        };
        let value = texts
            .last()
            .is_some_and(|text| text == "-l" || complete::takes_value(text));
        if value || raw.as_encoded_bytes().starts_with(b"-") {
            return Err(not_unicode(&raw));
        }
        refused.push(raw);
    }
    if let Some(raw) = refused.first()
        && !adds_books(&texts)
    {
        return Err(not_unicode(raw));
    }
    let refused = refused.iter().map(|raw| {
        let file = books::absolute(&raw.to_string_lossy());
        (file, not_unicode(raw).message)
    });
    Ok((texts, refused.collect()))
}

fn adds_books(args: &[String]) -> bool {
    matches!(
        args::parse(args),
        Ok(args::Parsed { action: args::Action::Run(call), .. })
            if call.command.path == ["book", "add"]
    )
}

fn not_unicode(raw: &OsString) -> CliError {
    CliError::usage(format!(
        "{raw:?} is not valid Unicode. If it is the name of a file, rename the file and try again."
    ))
}

pub fn main(args: Vec<OsString>, agent: Arc<dyn Agent>) -> i32 {
    let args = command_args(args);
    if args.first().is_some_and(|arg| arg == complete::COMPLETE) {
        let words: Vec<String> = args
            .iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        return complete_in_time(&words, agent);
    }
    let (args, refused_files) = match text_args(args) {
        Ok(args) => args,
        Err(error) => return report(&mut std::io::stderr(), &error),
    };
    // Do not lock the streams for the whole run: a thread of the server can warn on the standard
    // error while `release` waits for it.
    let mut stdout = std::io::stdout();
    let mut stderr = std::io::stderr();
    // These commands also work while a broken data folder or the app of another user would stop the
    // start.
    if commands::needs_no_library(&args) {
        return execute(None, &Env::default(), &args, &mut stdout, &mut stderr);
    }
    let Some(home) = std::env::home_dir() else {
        return report(&mut stderr, &CliError::usage("no home folder"));
    };
    let paths = ryn_core::config::Paths::for_home(&home);
    // A terminal draws each script.
    ryn_text::set_language(ryn_core::languages::decide(&paths, |_| true));
    let cache = paths.cache_root;
    // Before `connect`, which would start a command host.
    if commands::stops_the_host(&args) {
        return stop_host(&home, &args, &mut stdout, &mut stderr);
    }
    let (client, finder, holder) = match connect(&home, agent) {
        Ok(connected) => connected,
        Err(error) => return report(&mut stderr, &error.into()),
    };
    let env = Env {
        library: library_of_variable(),
        pretty: std::io::IsTerminal::is_terminal(&std::io::stdout()),
        holder,
        show: Some(Box::new(move |urls: &[String]| show_in_app(&finder, urls))),
        progress: std::io::IsTerminal::is_terminal(&std::io::stderr()),
        input: None,
        stop_host: None,
        refused_files,
        start: Some(Box::new(move |args| background::start(&cache, args))),
    };
    run(client.as_ref(), &env, &args, &mut stdout, &mut stderr)
}

fn library_of_variable() -> Option<String> {
    std::env::var("READWYN_LIBRARY")
        .ok()
        .filter(|l| !l.is_empty())
}

const COMPLETE_WAIT: std::time::Duration = std::time::Duration::from_secs(1);

fn complete_in_time(args: &[String], agent: Arc<dyn Agent>) -> i32 {
    let words = args[1..].to_vec();
    let mut found = None;
    if complete::needs_libraries(&words) {
        let (sender, receiver) = std::sync::mpsc::channel();
        let asked = words.clone();
        let started = std::thread::Builder::new()
            .name("cli-complete".into())
            .spawn(move || {
                let values = std::env::home_dir()
                    .and_then(|home| connect(&home, agent).ok())
                    .map(|(client, _, _)| {
                        let library = library_of_variable();
                        complete::candidates(&asked, library.as_deref(), Some(client.as_ref()))
                    });
                let _ = sender.send(values);
            });
        if started.is_ok() {
            found = receiver.recv_timeout(COMPLETE_WAIT).ok().flatten();
        }
    }
    let found = found.unwrap_or_else(|| complete::candidates(&words, None, None));
    let mut stdout = std::io::stdout().lock();
    for candidate in found {
        let _ = writeln!(stdout, "{}", candidate.line());
    }
    let _ = stdout.flush();
    0
}

fn stop_host(home: &Path, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let core = match Core::production(home) {
        Ok(core) => Arc::new(core),
        Err(error) => return report(err, &error.into()),
    };
    let identity = Identity {
        mac_id: core.device_id().to_owned(),
        mac_name: ryn_server::config::mac_name(),
    };
    let env = Env {
        pretty: std::io::IsTerminal::is_terminal(&std::io::stdout()),
        stop_host: Some(Box::new(move || host::stop(&core, &identity))),
        ..Env::default()
    };
    execute(None, &env, args, out, err)
}

fn connect(home: &Path, agent: Arc<dyn Agent>) -> ApiResult<(Arc<Client>, host::Finder, Holder)> {
    let core = Arc::new(Core::production(home)?);
    let identity = Identity {
        mac_id: core.device_id().to_owned(),
        mac_name: ryn_server::config::mac_name(),
    };
    let finder = host::Finder {
        core: core.clone(),
        identity: identity.clone(),
        agent: agent.clone(),
    };
    let wired = finder.find()?;
    let holder = Holder::of(&wired);
    let secrets = ryn_core::system_secrets(core.paths());
    let client = Arc::new(Client::new(
        core,
        Host::Socket(wired),
        identity,
        secrets,
        agent,
    ));
    client.set_host_finder(Box::new({
        let finder = finder.clone();
        move || finder.find()
    }));
    Ok((client, finder, holder))
}

fn show_in_app(finder: &host::Finder, urls: &[String]) -> ApiResult<()> {
    finder.find()?.show_urls(urls)
}

pub(crate) fn start_app(urls: &[String]) -> ApiResult<()> {
    let program = std::env::current_exe()
        .map_err(|e| ApiError::other(format!("cannot find the app: {e}")))?;
    let mut command = app_command(&program);
    command.args(urls.iter().filter(|url| app_url(url)));
    command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    command
        .spawn()
        .map(drop)
        .map_err(|e| ApiError::other(format!("cannot start the app: {e}")))
}

/// `--cli-host` or `--server` would start the program in another role, and `open -a` would read a
/// word that starts with `-` as its own option.
fn app_url(url: &str) -> bool {
    url.starts_with("file://") || url.starts_with("readwyn://")
}

/// On macOS, `program` can be the link `readwyn-cli`, which is in no bundle and runs the command
/// line.
fn app_command(program: &Path) -> std::process::Command {
    let mut program = ryn_api::child::executable(program);
    if cfg!(unix)
        && let Ok(file) = program.canonicalize()
    {
        program = file;
    }
    let bundle = program
        .ancestors()
        .find(|folder| folder.extension().is_some_and(|e| e == "app"));
    match bundle {
        Some(bundle) if Path::new("/usr/bin/open").exists() => {
            let mut command = std::process::Command::new("/usr/bin/open");
            command.arg("-a").arg(bundle);
            command
        }
        _ => std::process::Command::new(&program),
    }
}

pub fn run(
    backend: &dyn Backend,
    env: &Env,
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    execute(Some(backend), env, args, out, err)
}

fn execute(
    backend: Option<&dyn Backend>,
    env: &Env,
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    if complete::wanted(args) {
        for candidate in complete::candidates(&args[1..], env.library.as_deref(), backend) {
            let _ = writeln!(out, "{}", candidate.line());
        }
        return 0;
    }
    let parsed = match args::parse(args) {
        Ok(parsed) => parsed,
        Err(error) => return report(err, &error),
    };
    let pretty = env.pretty || parsed.pretty;
    let result = match &parsed.action {
        args::Action::Help(text) => Ok(Output::Text(text.clone())),
        args::Action::Run(call) => {
            let mut ctx = commands::Ctx {
                backend,
                env,
                call,
                library: parsed.library.clone().or_else(|| env.library.clone()),
            };
            ctx.deadline().and_then(|_| (call.command.run)(&mut ctx))
        }
    };
    let printed = result.and_then(|output| match &parsed.action {
        args::Action::Run(call) => lists::shape(output, call),
        args::Action::Help(_) => Ok(output),
    });
    match printed {
        Ok(output) => print(output, pretty, out, err),
        Err(error) => report(err, &error),
    }
}

fn print(output: Output, pretty: bool, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let only_copy = matches!(output, Output::OnlyCopy(_));
    let bytes = match output {
        Output::Json(value) | Output::List(value, _) | Output::OnlyCopy(value) => {
            (json_text(&value, pretty) + "\n").into_bytes()
        }
        Output::Bytes(bytes) => bytes,
        Output::Text(mut text) => {
            text.retain(|c| !controls_terminal(c));
            if !text.is_empty() && !text.ends_with('\n') {
                text.push('\n');
            }
            text.into_bytes()
        }
    };
    let Err(error) = out.write_all(&bytes).and_then(|()| out.flush()) else {
        return 0;
    };
    if error.kind() == std::io::ErrorKind::BrokenPipe && !only_copy {
        return 0;
    }
    let mut message = format!("the command ran, but its output cannot be written: {error}");
    if only_copy {
        let _ = err.write_all(&bytes);
        message.push_str(". The output is before this error");
    }
    report(
        err,
        &CliError {
            kind: "io",
            message,
        },
    )
}

fn controls_terminal(c: char) -> bool {
    c.is_control() && c != '\n' && c != '\t'
}

pub(crate) fn json_text(value: &Value, pretty: bool) -> String {
    let text = if pretty {
        serde_json::to_string_pretty(value)
    } else {
        serde_json::to_string(value)
    };
    // serde_json leaves U+007F to U+009F as they are, and a terminal obeys some of them.
    let mut out = String::new();
    for c in text.unwrap_or_default().chars() {
        if controls_terminal(c) {
            out.push_str(&format!("\\u{:04x}", u32::from(c)));
        } else {
            out.push(c);
        }
    }
    out
}

fn report(err: &mut dyn Write, error: &CliError) -> i32 {
    let value = serde_json::json!({ "error": { "kind": error.kind, "message": error.message } });
    let _ = writeln!(err, "{}", json_text(&value, false));
    error.status()
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
