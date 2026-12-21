//! The other computer of a journey: a real `ryn-server` process (`crates/ryn-headless`)
//! with its own home, its own libraries, and books, in the guest beside the app (no second
//! VM). `{server}` in a `type` step and in the arguments of `readwyn-cli` is its address,
//! and `{server-code}` a new pairing code of it (`share-pair`, `offline`). The fault N and
//! the verbs `cut_network` and `restore_network` cut the network to it (`crate::faults`).
//! A `server` check runs `ryn-check` on it.
//!
//! - The programs `ryn-server` and `ryn-check` are beside the guest: the host installs
//!   them with it.
//! - The home is `/tmp/ryn-journeys-server-<pid>`. The server listens only on [`IP`] at
//!   the port [`PORT`] (`ListenAddress::Network`), so no other computer reaches it, and
//!   `allow` gives a level only to a device of the guest. Its address is always
//!   [`ADDRESS`]: an address of the loopback network that only the server uses, so the
//!   fault N can take its route away on Linux. macOS has only `127.0.0.1` on `lo0`: `start` adds `127.0.0.2` as an
//!   alias, and the sentry takes it away.
//! - `ryn-check` adds the books through the Unix socket of the server, as a program of the
//!   owner of that computer.
//! - With `allow`, the owner of the other computer allows each request to pair, at once,
//!   with that level (`ryn-server allow`): a journey pairs in Settings › Other devices
//!   (`fault-network.json`).
//! - With `code`, `{server-code}` is a new code of `ryn-server code` with that level: a
//!   journey types it in the code field of Settings › Other devices (`share-pair.json`).
//! - When the guest process ends, a sentry stops the server and removes its home.
//! - `readwyn-cli connect {server} --yes`, then `readwyn-cli pair ask`, does not pair: each
//!   command is its own client, and a pending pairing stays in the process of `connect`
//!   (`Client::keep_pending`), so `pair ask` answers "Connect to the other Mac first."

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::Duration;

use serde::Deserialize;

use crate::faults::{As, Sentry, as_root};
use crate::journey::{Book, BookFormat, Result};
use crate::wait::until;
use ryn_api::command_line::shell_word;

/// The IP address of the other computer.
pub const IP: &str = "127.0.0.2";

/// The port of the other computer.
pub const PORT: u16 = 52741;

/// The address of the other computer: `{server}`, and the text that a journey types in
/// the address field of Settings › Other devices.
pub const ADDRESS: &str = "127.0.0.2:52741";

/// The time that the server has to start and to answer.
const START_LIMIT: Duration = Duration::from_secs(60);

/// The time of one call of `ryn-server` or `ryn-check`.
const CALL_LIMIT: Duration = Duration::from_secs(60);

/// The time between two reads of the requests to pair, with `allow`.
const OWNER_POLL: Duration = Duration::from_millis(250);

/// The log of the server of the last run.
const LOG: &str = "/tmp/ryn-journeys-server.log";

/// The `server` section of a journey file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    /// The books of the library of the other computer.
    #[serde(default)]
    pub books: Vec<Book>,
    /// The level that the owner of the other computer gives each request to pair, at once:
    /// `guest`, `reading`, or `admin`. Without it, no request is answered.
    #[serde(default)]
    pub allow: Option<String>,
    /// The level of the pairing codes of `{server-code}`: `guest`, `reading`, or `admin`.
    #[serde(default)]
    pub code: Option<String>,
}

/// The levels of `allow`.
const LEVELS: [&str; 3] = ["guest", "reading", "admin"];

impl Section {
    /// True if no level of the section (`allow`, `code`) is `admin`. The other computer
    /// then refuses `readwyn-cli library check` of its libraries with exit status 5: only
    /// the level Admin checks the files of the other computer.
    pub fn below_admin(&self) -> bool {
        [&self.allow, &self.code]
            .iter()
            .all(|level| level.as_deref() != Some("admin"))
    }
}

/// Checks the section when the journey file is read.
pub fn validate(section: &Section) -> Result<()> {
    for (key, level) in [("allow", &section.allow), ("code", &section.code)] {
        if let Some(level) = level
            && !LEVELS.contains(&level.as_str())
        {
            return Err(format!(
                "the {key} of the server section is the level {level:?}: guest, reading, or admin"
            ));
        }
    }
    for book in &section.books {
        if book.copy_of.is_some() {
            return Err(format!(
                "the book {:?} of the server is a copy: the server has no duplicates",
                book.file
            ));
        }
        if book.format != BookFormat::Broken && book.title.is_none() {
            return Err(format!(
                "the book {:?} of the server has no title",
                book.file
            ));
        }
    }
    Ok(())
}

/// The address and the port of the server that runs, for the fault N.
static RUNNING: Mutex<Option<(String, u16)>> = Mutex::new(None);

/// The address and the port of the other computer, if this run started it.
pub fn running() -> Option<(String, u16)> {
    RUNNING.lock().ok().and_then(|r| r.clone())
}

/// The other computer that a run started.
#[derive(Debug, Clone)]
pub struct Server {
    programs: Programs,
    home: PathBuf,
    /// The level of the codes of `{server-code}`.
    code: Option<String>,
    /// [`Section::below_admin`] of the section.
    below_admin: bool,
}

impl Server {
    /// [`Section::below_admin`] of the section of this computer.
    pub fn below_admin(&self) -> bool {
        self.below_admin
    }

    /// The address, for `{server}`.
    pub fn address(&self) -> &'static str {
        ADDRESS
    }

    /// A new pairing code (`ryn-server code LEVEL`): the first line of its output.
    pub fn code(&self) -> Result<String> {
        let level = self
            .code
            .as_deref()
            .ok_or("{server-code} without the code of the server section")?;
        let made = self
            .programs
            .call(&self.programs.server, &self.home, &["code", level])?;
        pairing_code(&made)
    }

    /// `ryn-check` with `args` in the home of the server: its JSON answer
    /// ([`check_json`]).
    pub fn check(&self, args: &[String]) -> Result<(String, serde_json::Value)> {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let answer = self
            .programs
            .call(&self.programs.check, &self.home, &args)?;
        let json = check_json(&answer)?;
        Ok((answer, json))
    }
}

/// The pairing code of the output of `ryn-server code`: its first line, six digits.
pub fn pairing_code(output: &str) -> Result<String> {
    let code = output.lines().next().unwrap_or_default().trim();
    if code.len() == 6 && code.bytes().all(|b| b.is_ascii_digit()) {
        Ok(code.to_owned())
    } else {
        Err(format!(
            "ryn-server code gave no code of six digits: {output:?}"
        ))
    }
}

/// The answer of `ryn-check`: the JSON line of one command, or the list of the lines of
/// several commands. A line with `error` is an error.
pub fn check_json(answer: &str) -> Result<serde_json::Value> {
    check_answer(answer)?;
    let mut lines = Vec::new();
    for line in answer.lines().filter(|l| !l.trim().is_empty()) {
        lines.push(serde_json::from_str(line).map_err(|e| format!("ryn-check: {e}: {line}"))?);
    }
    match lines.len() {
        0 => Err("ryn-check gave no answer".into()),
        1 => Ok(lines.remove(0)),
        _ => Ok(serde_json::Value::Array(lines)),
    }
}

/// Starts the server in the guest before the first step.
pub fn start(section: &Section) -> Result<Server> {
    let programs = programs()?;
    let home = Path::new(HOMES.0).join(format!("{}{}", HOMES.1, std::process::id()));
    if home.exists() {
        std::fs::remove_dir_all(&home).map_err(|e| format!("{}: {e}", home.display()))?;
    }
    let app = app_folder(&home);
    std::fs::create_dir_all(&app).map_err(|e| format!("{}: {e}", app.display()))?;
    if cfg!(target_os = "macos") {
        as_root(&format!("ifconfig lo0 alias {IP} up"))?;
        Sentry::start(
            "server-address",
            As::Root,
            &format!("ifconfig lo0 -alias {IP} 2>/dev/null\n"),
        )?;
    }
    let port = free_port()?;
    let config = serde_json::json!({
        "enabled": true,
        "listen": {"kind": "network", "address": IP},
        "port": port,
    });
    let file = app.join("server.json");
    std::fs::write(&file, config.to_string()).map_err(|e| format!("{}: {e}", file.display()))?;
    let log = std::fs::File::create(LOG).map_err(|e| format!("{LOG}: {e}"))?;
    let err = log.try_clone().map_err(|e| format!("{LOG}: {e}"))?;
    let mut server = programs.command(&programs.server, &home);
    server
        .arg("run")
        .stdin(Stdio::null())
        .stdout(log)
        .stderr(err);
    std::os::unix::process::CommandExt::process_group(&mut server, 0);
    let child = server
        .spawn()
        .map_err(|e| format!("{}: {e}", programs.server.display()))?;
    Sentry::start(
        "server",
        As::User,
        &format!(
            "kill {pid} 2>/dev/null\nsleep 2\nkill -9 {pid} 2>/dev/null\nrm -rf {home}\n",
            pid = child.id(),
            home = shell_word(&home.display().to_string())
        ),
    )?;
    until(START_LIMIT, Duration::from_millis(200), || {
        programs
            .call(&programs.server, &home, &["status"])
            .map(|_| ())
    })
    .map_err(|e| format!("the other computer did not start (log {LOG}): {e}"))?;
    add_books(&programs, &home, &section.books)?;
    if let Some(level) = &section.allow {
        let (programs, home, level) = (programs.clone(), home.clone(), level.clone());
        std::thread::spawn(move || owner(&programs, &home, &level));
    }
    if let Ok(mut running) = RUNNING.lock() {
        *running = Some((IP.to_owned(), port));
    }
    Ok(Server {
        programs,
        home,
        code: section.code.clone(),
        below_admin: section.below_admin(),
    })
}

/// The programs of the other computer.
#[derive(Debug, Clone)]
struct Programs {
    server: PathBuf,
    check: PathBuf,
}

/// `ryn-server` and `ryn-check`, beside the program of the guest.
fn programs() -> Result<Programs> {
    let guest = std::env::current_exe().map_err(|e| format!("the guest program: {e}"))?;
    let folder = guest.parent().ok_or("the guest program has no folder")?;
    let programs = Programs {
        server: folder.join("ryn-server"),
        check: folder.join("ryn-check"),
    };
    for program in [&programs.server, &programs.check] {
        if !program.exists() {
            return Err(format!(
                "{} is not installed beside the guest (the host installs it)",
                program.display()
            ));
        }
    }
    Ok(programs)
}

impl Programs {
    /// A program of the owner of the other computer: its home is `home`, and no variable
    /// of the folders of the user of the guest or of the sandbox reaches it.
    fn command(&self, program: &Path, home: &Path) -> Command {
        let mut command = Command::new(program);
        command.env("HOME", home);
        for variable in [
            "XDG_DATA_HOME",
            "XDG_CACHE_HOME",
            "XDG_CONFIG_HOME",
            "XDG_STATE_HOME",
            "APP_SANDBOX_CONTAINER_ID",
        ] {
            command.env_remove(variable);
        }
        command
    }

    /// Runs `program` with `args` in `home`: its standard output, or the error.
    fn call(&self, program: &Path, home: &Path, args: &[&str]) -> Result<String> {
        let mut command = self.command(program, home);
        command.args(args);
        let name = program.file_name().unwrap_or_default().to_string_lossy();
        match ryn_api::child::run(&mut command, None, CALL_LIMIT) {
            Ok(done) if done.status.success() => {
                Ok(String::from_utf8_lossy(&done.stdout).into_owned())
            }
            Ok(done) => Err(format!(
                "{name} {}: {}: {}{}",
                args.join(" "),
                done.status,
                String::from_utf8_lossy(&done.stdout).trim(),
                String::from_utf8_lossy(&done.stderr).trim()
            )),
            Err(e) => Err(format!("{name} {}: {e}", args.join(" "))),
        }
    }
}

/// The app folder of the home `home`, as `ryn_core::config::Paths` makes it.
fn app_folder(home: &Path) -> PathBuf {
    if cfg!(target_os = "macos") {
        home.join("Library/Application Support/readwyn")
    } else {
        home.join(".local/share/readwyn")
    }
}

/// [`PORT`] at [`IP`], if no program of the guest uses it now. The sentry of an earlier
/// guest stopped its server.
fn free_port() -> Result<u16> {
    std::net::TcpListener::bind((IP, PORT))
        .map(|_| PORT)
        .map_err(|e| format!("the port {PORT} of the other computer is in use: {e}"))
}

/// Writes the books into the home of the server and adds them to its first library with
/// `ryn-check`, through the socket of the server.
fn add_books(programs: &Programs, home: &Path, books: &[Book]) -> Result<()> {
    if books.is_empty() {
        return Ok(());
    }
    let folder = home.join("books");
    crate::books::write(books, &folder)?;
    let libraries = programs.call(&programs.check, home, &["libraries"])?;
    if !libraries.contains("\"id\"") {
        let made = programs.call(&programs.check, home, &["new-library", "Library"])?;
        check_answer(&made)?;
    }
    for book in books {
        let file = folder.join(&book.file).display().to_string();
        let answer = programs.call(&programs.check, home, &["add", &file])?;
        added(&answer).map_err(|e| format!("the book {:?} of the server: {e}", book.file))?;
    }
    Ok(())
}

/// The answer of `ryn-check add`: an error unless it added the book. A book with the text
/// of a book of the library goes to the review of the server (`review`), not into the
/// library. The text of `crates/ryn-fixtures` depends only on `chapters` and `paragraphs`,
/// and the fingerprints of two long books share 3 of their 4 samples ("Same text"): a
/// second book of the server is short (2 chapters of 5 paragraphs), so it has no full
/// fingerprint (`share-pair.json`).
pub fn added(answer: &str) -> Result<()> {
    let json = check_json(answer)?;
    match json.pointer("/ok/added") {
        Some(serde_json::Value::Array(ids)) if !ids.is_empty() => Ok(()),
        _ => Err(format!("ryn-check add added nothing: {}", answer.trim())),
    }
}

/// The answer of `ryn-check`: one JSON line for each command, with `ok` or `error`.
pub fn check_answer(answer: &str) -> Result<()> {
    for line in answer.lines().filter(|l| !l.trim().is_empty()) {
        let json: serde_json::Value =
            serde_json::from_str(line).map_err(|e| format!("ryn-check: {e}: {line}"))?;
        if json.get("error").is_some() {
            return Err(format!("ryn-check: {line}"));
        }
    }
    Ok(())
}

/// The requests to pair in the output of `ryn-server devices`: the ID of each device that
/// asks to connect.
pub fn requests(devices: &str) -> Vec<&str> {
    devices
        .lines()
        .filter(|line| line.contains("\tasks to connect\t"))
        .filter_map(|line| line.split('\t').next())
        .collect()
}

/// The owner of the other computer: allows each request to pair with `level`, for the
/// rest of the run.
fn owner(programs: &Programs, home: &Path, level: &str) {
    loop {
        if let Ok(devices) = programs.call(&programs.server, home, &["devices"]) {
            for device in requests(&devices) {
                let _ = programs.call(&programs.server, home, &["allow", device, level]);
            }
        }
        std::thread::sleep(OWNER_POLL);
    }
}

/// The folder of the homes of the other computer, and the start of their names.
const HOMES: (&str, &str) = ("/tmp", "ryn-journeys-server-");

/// What a run with the other computer can leave in the VM: a `ryn-server` process, its
/// home, and on macOS the alias of `lo0`.
pub fn leftovers() -> Result<Vec<String>> {
    let mut left = Vec::new();
    let mut pgrep = Command::new("pgrep");
    pgrep.args(["-x", "ryn-server"]);
    // pgrep ends with status 1 if no process matches.
    let pids = ryn_api::child::run(&mut pgrep, None, CALL_LIMIT)
        .map(|done| String::from_utf8_lossy(&done.stdout).into_owned())
        .map_err(|e| format!("pgrep -x ryn-server: {e}"))?;
    for pid in pids.split_whitespace() {
        left.push(format!("the ryn-server process {pid}"));
    }
    let (folder, start) = HOMES;
    if let Ok(entries) = std::fs::read_dir(folder) {
        for entry in entries.flatten() {
            // The logs of the sentries, such as `ryn-journeys-server-address.log`, have the
            // same start: a home is a folder.
            if entry.file_name().to_string_lossy().starts_with(start) && entry.path().is_dir() {
                left.push(format!(
                    "the home {} of the other computer",
                    entry.path().display()
                ));
            }
        }
    }
    if cfg!(target_os = "macos") {
        let mut ifconfig = Command::new("ifconfig");
        ifconfig.arg("lo0");
        let lo0 = crate::faults::output(&mut ifconfig)?;
        if has_alias(&lo0) {
            left.push(format!("the alias {IP} of lo0"));
        }
    }
    Ok(left)
}

/// True if the output of `ifconfig lo0` has the address of the other computer.
pub fn has_alias(lo0: &str) -> bool {
    lo0.lines()
        .any(|line| line.split_whitespace().take(2).eq(["inet", IP]))
}

/// The script of root that stops each `ryn-server` process, removes the homes of the other
/// computer, and on macOS takes the alias of `lo0` away. The VM of a lease runs no other
/// `ryn-server`.
pub fn teardown_script() -> String {
    let (folder, start) = HOMES;
    let mut script = format!(
        "pkill -x ryn-server 2>/dev/null && sleep 2\npkill -9 -x ryn-server 2>/dev/null\nfind {folder} -maxdepth 1 -type d -name '{start}*' -exec rm -rf {{}} +\n"
    );
    if cfg!(target_os = "macos") {
        script.push_str(&format!("ifconfig lo0 -alias {IP} 2>/dev/null\n"));
    }
    script.push_str("true\n");
    script
}

#[cfg(test)]
#[path = "server_tests.rs"]
mod tests;
