//! `readwyn-cli`: the command-line program of the Readwyn app.
//!
//! A person or an agent that runs commands uses Readwyn with it, without the window: it lists
//! and finds books, reads their text, edits their details, keeps the reading status, the
//! shelves, the highlights, and My Words, imports, and sends books to an e-reader.
//!
//! It is the app without the window, as `ryn-check` is: it builds the same `Client` as
//! `readwyn`. A command never holds the libraries itself: it connects to the process that
//! holds them, through its socket. If the app or the background server runs, that is the
//! process. Else the command starts the command host (`readwyn --cli-host`, [`host`]) and
//! connects to it. So the program behaves the same whether the app is open or closed.
//!
//! The program `readwyn` runs this crate ([`wanted`], [`main`]): the crate has no program of
//! its own, so the app carries the business logic once.
//!
//! Each command prints JSON on the standard output, compact unless `--pretty` or a terminal.
//! `book text` and `highlights export` print text. An error prints
//! `{"error":{"kind":…,"message":…}}` on the standard error, with an exit status for each
//! kind of error (`status_of`).

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

mod args;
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

use std::io::Write;
use std::path::Path;
use std::sync::Arc;

use ryn_api::calls::Backend;
use ryn_api::{ApiError, ApiResult, ErrorKind};
use ryn_client::{Agent, Client, Host, Identity};
use ryn_core::Core;
use serde_json::Value;

pub use commands::{COMMANDS, Command, Opt};

/// The name of the program, as the user types it.
pub const PROGRAM: &str = "readwyn-cli";

pub use host::Holder;

/// Shows URLs in the app: the URL of a book file opens the book in the reader.
pub type Show = Box<dyn Fn(&[String]) -> ApiResult<()>>;

/// What a run knows besides its arguments.
#[derive(Default)]
pub struct Env {
    /// The library of `READWYN_LIBRARY`: a name or an ID. `--library` wins over it.
    pub library: Option<String>,
    /// Indented JSON: the standard output is a terminal.
    pub pretty: bool,
    pub holder: Holder,
    /// Hands URLs to the app, which starts if it does not run. `None` if the program cannot.
    pub show: Option<Show>,
    /// The standard error is a terminal: a command that waits for a job writes its progress
    /// there.
    pub progress: bool,
    /// The standard input of a test. `None` reads the standard input of the process.
    pub input: Option<String>,
    /// Stops the command host (`host stop`): its process ID, or `None` if no command host
    /// holds the libraries. `None` if the program cannot.
    pub stop_host: Option<StopHost>,
}

/// Stops the command host, if it holds the libraries, and gives its process ID.
pub type StopHost = Box<dyn Fn() -> ApiResult<Option<u32>>>;

/// An error of a command: a wrong command line (`usage`) or an error of Readwyn.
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

    /// A wait that reached its limit (`--timeout`). The job goes on.
    pub(crate) fn timeout(message: impl Into<String>) -> CliError {
        CliError {
            kind: "timeout",
            message: message.into(),
        }
    }

    /// The exit status of the kind of the error (`status_of`).
    fn status(&self) -> i32 {
        status_of(self.kind)
    }
}

/// The exit status of an error of kind `kind`: 2 for a wrong command line, 3 for a thing
/// that is not found, 4 for the network, 5 for an action that the level does not allow, 6
/// for a wait that reached its limit, and 1 for any other error.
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

/// What a command prints.
pub(crate) enum Output {
    Json(Value),
    Text(String),
    /// JSON with lists: each pointer (RFC 6901) names an array of the value whose items
    /// `--fields` narrows and `--jsonl` prints one on each line. `""` is the value itself.
    List(Value, &'static [&'static str]),
    /// JSON with the only copy of something that the command deleted. If the standard output
    /// does not take it, the standard error gets it.
    OnlyCopy(Value),
    /// Bytes as they are: the image of `comic page --out -`.
    Bytes(Vec<u8>),
}

/// True if the program runs as `readwyn-cli`: the name of the program (a link to `readwyn`)
/// or the first argument `--cli` (the launcher of Windows and Linux).
pub fn wanted(args: &[String]) -> bool {
    // The last part of the path, after `/` or the `\\` of Windows, without its extension.
    let named = args
        .first()
        .and_then(|program| program.rsplit(['/', '\\']).next())
        .and_then(|name| Path::new(name).file_stem())
        .is_some_and(|stem| stem.eq_ignore_ascii_case(PROGRAM));
    named || args.get(1).is_some_and(|arg| arg == "--cli")
}

/// The arguments of the command: without the program and without `--cli`.
fn command_args(args: Vec<String>) -> Vec<String> {
    let mut rest: Vec<String> = args.into_iter().skip(1).collect();
    if rest.first().is_some_and(|arg| arg == "--cli") {
        rest.remove(0);
    }
    rest
}

/// Runs `readwyn-cli` with the arguments of the program, and returns its exit status.
/// `agent` is the agent of the background server of the app: with it, a command waits for
/// the background server at login, as the app does.
pub fn main(args: Vec<String>, agent: Arc<dyn Agent>) -> i32 {
    let args = command_args(args);
    if complete::wanted(&args) {
        return complete_in_time(&args, agent);
    }
    // Each write locks the stream, not the whole run: a thread of the server (the key of the
    // server) can warn on the standard error while `release` waits for it.
    let mut stdout = std::io::stdout();
    let mut stderr = std::io::stderr();
    // The help, the version, and a wrong command line need no library: they also work while
    // another user's app or a broken data folder would stop the start.
    if needs_no_backend(&args) {
        return execute(None, &Env::default(), &args, &mut stdout, &mut stderr);
    }
    let Some(home) = std::env::home_dir() else {
        return report(&mut stderr, &CliError::usage("no home folder"));
    };
    let paths = ryn_core::config::Paths::for_home(&home);
    // The language of the messages of Readwyn. A terminal draws each script, so each
    // language draws.
    ryn_text::set_language(ryn_core::languages::decide(&paths, |_| true));
    // `host stop` starts no command host to stop it.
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
    };
    run(client.as_ref(), &env, &args, &mut stdout, &mut stderr)
}

/// The library of `READWYN_LIBRARY`. An empty value is no library.
fn library_of_variable() -> Option<String> {
    std::env::var("READWYN_LIBRARY")
        .ok()
        .filter(|l| !l.is_empty())
}

/// The time that a completion waits for the values of the libraries (the module doc of
/// [`complete`]).
const COMPLETE_WAIT: std::time::Duration = std::time::Duration::from_secs(1);

/// Runs `__complete WORDS`. The values of the libraries come within [`COMPLETE_WAIT`], or the
/// answer has none: a Tab never waits for the start of the command host. A completion
/// without such values connects to nothing.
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

/// Runs `host stop`: it stops the command host if it runs, and starts none.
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

/// True if `args` give the help, the version, or a wrong command line: the run answers
/// without the libraries.
fn needs_no_backend(args: &[String]) -> bool {
    commands::needs_no_library(args) || args::parse(args).is_err()
}

/// The client of the app, connected to the process that holds the libraries: the app, the
/// background server, or the command host, which the command starts if no process holds
/// them. After the holder went away, the client finds the next one in the same way: it never
/// takes the libraries itself.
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

/// Hands `urls` to the app through the socket of the process that holds the libraries.
/// The background server starts the app if it does not run. The command host gives the
/// libraries up first, so that the app can take them, and starts the app.
fn show_in_app(finder: &host::Finder, urls: &[String]) -> ApiResult<()> {
    finder.find()?.show_urls(urls)
}

/// Starts the app with `urls`, as the system does for a double click. Only the URLs of
/// [`app_url`] go to the app: a word such as `--cli-host` or `--server` would start the
/// program in another role, and `open -a` would read a word with `-` as its own option.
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

/// True if `url` is a URL that the app opens: a file, or a link of Readwyn. Only `file://`
/// and `readwyn://` URLs go to the app: a word such as `--cli-host` or `--server` would
/// start the program in another role, and `open -a` would read a word that starts with
/// `-` as its own option.
fn app_url(url: &str) -> bool {
    url.starts_with("file://") || url.starts_with("readwyn://")
}

/// The command that starts the app: `open -a` of the bundle on macOS, so that the system
/// starts the one app; the program itself elsewhere. On macOS, `program` can be the link
/// `readwyn-cli`, which is in no bundle and runs the command line: the file behind the link
/// counts. Windows has no such link.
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

/// Runs one command line on `backend` and returns the exit status (`status_of`).
pub fn run(
    backend: &dyn Backend,
    env: &Env,
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    execute(Some(backend), env, args, out, err)
}

/// Runs one command line. The help and the version run without a backend.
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
            (call.command.run)(&mut ctx)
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

/// Prints `output` and returns the exit status. An output that cannot be written, as on a full
/// disk, is an error of the kind `io`: a script must not take a cut file for the answer. A
/// closed pipe (`| head`) is no error, except for [`Output::OnlyCopy`].
fn print(output: Output, pretty: bool, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let only_copy = matches!(output, Output::OnlyCopy(_));
    let bytes = match output {
        Output::Json(value) | Output::List(value, _) | Output::OnlyCopy(value) => {
            (json_text(&value, pretty) + "\n").into_bytes()
        }
        Output::Bytes(bytes) => bytes,
        Output::Text(mut text) => {
            text.retain(|c| !controls_terminal(c));
            // An empty list of `--jsonl` prints nothing.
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

/// Prints `error` as JSON on the standard error and returns its exit status.
fn report(err: &mut dyn Write, error: &CliError) -> i32 {
    let value = serde_json::json!({ "error": { "kind": error.kind, "message": error.message } });
    let _ = writeln!(err, "{}", json_text(&value, false));
    error.status()
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
