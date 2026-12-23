//! The command-line program as a user runs it: the program `readwyn` with `--cli`, in a home
//! of its own, as separate processes. The tests of
//! `crates/ryn-cli/tests/` run the commands without a process; these check what only the
//! processes show: their exit, and the command host that holds the libraries for them while
//! no app runs.
//!
//! Linux only: the command host reads the key of the server from the secret store of the
//! system, and on macOS that is the Keychain of the user, not of the home. The D-Bus address
//! of the tests names no bus, so the Secret Service fails at once, as on a computer without
//! one. The process checks read `/proc`.

#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{JobId, JobState};
use ryn_core::config::Paths;
use serde_json::Value;

/// A home of its own. The command host of the home stops with the home.
struct Home {
    dir: tempfile::TempDir,
    /// The program of the commands: a copy that a test can replace, or the built program.
    program: PathBuf,
    /// `READWYN_HOST_IDLE` of the commands: the idle time of the command host.
    idle: &'static str,
    /// `READWYN_HOST_HOLD_JOBS` of the commands: the jobs of the command host wait before
    /// their first step until the command host stops.
    hold_jobs: bool,
}

impl Home {
    fn new() -> Home {
        Home::with_idle("20")
    }

    fn with_idle(idle: &'static str) -> Home {
        Home {
            dir: tempfile::tempdir().unwrap(),
            program: PathBuf::from(env!("CARGO_BIN_EXE_readwyn")),
            idle,
            hold_jobs: false,
        }
    }

    /// A home whose command host holds its jobs before their first step.
    fn holding_jobs() -> Home {
        Home {
            dir: tempfile::tempdir().unwrap(),
            program: PathBuf::from(env!("CARGO_BIN_EXE_readwyn")),
            idle: "20",
            hold_jobs: true,
        }
    }

    fn path(&self) -> &Path {
        self.dir.path()
    }

    fn paths(&self) -> Paths {
        Paths::for_home(self.path())
    }

    /// Runs `readwyn --cli ARGS`, and fails the test if it runs longer than a minute.
    fn cli(&self, args: &[&str]) -> Output {
        self.cli_with(None, args)
    }

    /// [`Home::cli`] while `READWYN_LIBRARY` is `library`.
    fn cli_with(&self, library: Option<&str>, args: &[&str]) -> Output {
        let mut command = Command::new(&self.program);
        if self.hold_jobs {
            command.env(ryn_knobs::HOST_HOLD_JOBS.name(), "1");
        }
        let mut child = command
            .arg("--cli")
            .args(args)
            .env("HOME", self.path())
            .env_remove("XDG_DATA_HOME")
            .env_remove("XDG_CACHE_HOME")
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("READWYN_LIBRARY")
            .env_remove(ryn_knobs::LANGUAGE.name())
            .envs(library.map(|name| ("READWYN_LIBRARY", name)))
            .env(ryn_knobs::HOST_IDLE.name(), self.idle)
            .env(
                "DBUS_SESSION_BUS_ADDRESS",
                "unix:path=/nonexistent/readwyn-test-bus",
            )
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let start = Instant::now();
        while child.try_wait().unwrap().is_none() {
            if start.elapsed() > Duration::from_secs(60) {
                let _ = child.kill();
                let output = child.wait_with_output().unwrap();
                panic!(
                    "readwyn --cli {args:?} did not end: {}{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        child.wait_with_output().unwrap()
    }

    /// The JSON of a command that must succeed.
    fn json(&self, args: &[&str]) -> Value {
        let output = self.cli(args);
        assert!(output.status.success(), "{args:?}: {output:?}");
        serde_json::from_slice(&output.stdout)
            .unwrap_or_else(|e| panic!("{args:?}: no JSON ({e}): {output:?}"))
    }

    /// The process ID of the command host, from `status`.
    fn host_pid(&self) -> u32 {
        let status = self.json(&["status"]);
        assert_eq!(status["holder"], "command-host", "{status}");
        u32::try_from(status["command_host_pid"].as_u64().unwrap()).unwrap()
    }

    /// A calibre library of the sample books in the home.
    fn calibre(&self) -> PathBuf {
        let root = self.path().join("Calibre Library");
        ryn_fixtures::calibre::write_standard_library(&root);
        root
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = self.cli(&["host", "stop"]);
    }
}

/// True while process `pid` runs: it is in `/proc` and is no zombie.
fn runs(pid: u32) -> bool {
    let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
        return false;
    };
    // The state follows the name in parentheses: `PID (NAME) STATE ...`.
    let state = stat
        .rsplit(')')
        .next()
        .and_then(|rest| rest.split_whitespace().next());
    state != Some("Z")
}

fn ends_within(pid: u32, time: Duration) -> bool {
    let deadline = Instant::now() + time;
    while runs(pid) {
        if Instant::now() > deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    true
}

/// The inodes of the sockets of process `pid`.
fn socket_inodes(pid: u32) -> Vec<String> {
    std::fs::read_dir(format!("/proc/{pid}/fd"))
        .unwrap()
        .flatten()
        .filter_map(|fd| {
            let target = std::fs::read_link(fd.path()).ok()?;
            let target = target.to_string_lossy();
            Some(
                target
                    .strip_prefix("socket:[")?
                    .strip_suffix(']')?
                    .to_owned(),
            )
        })
        .collect()
}

/// The inodes of the TCP sockets that listen, from `/proc/PID/net/tcp` and `tcp6`: the
/// state `0A` is LISTEN.
fn listening_tcp_inodes(pid: u32) -> Vec<String> {
    let mut inodes = Vec::new();
    for table in ["tcp", "tcp6"] {
        let Ok(text) = std::fs::read_to_string(format!("/proc/{pid}/net/{table}")) else {
            continue;
        };
        for line in text.lines().skip(1) {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.get(3) == Some(&"0A")
                && let Some(inode) = fields.get(9)
            {
                inodes.push((*inode).to_owned());
            }
        }
    }
    inodes
}

/// The first command starts the command host, also while the key of the server cannot be
/// read. The command ends; the command host holds the libraries for the next command.
#[test]
fn a_command_starts_the_command_host_without_a_secret_service() {
    let home = Home::new();
    let libraries = home.json(&["libraries"]);
    assert_eq!(libraries.as_array().map(Vec::len), Some(1), "{libraries}");
    let pid = home.host_pid();
    assert!(runs(pid));
    assert_ne!(pid, std::process::id());
    // The next command reaches the same command host.
    assert_eq!(home.host_pid(), pid);
    // `host stop` stops it at once, and starts none.
    let stopped = home.json(&["host", "stop"]);
    assert_eq!(stopped["stopped"], pid, "{stopped}");
    assert!(ends_within(pid, Duration::from_secs(10)));
    assert_eq!(home.json(&["host", "stop"])["stopped"], Value::Null);
}

/// The first library and the messages of a command are in the language of the app, also if
/// the first command runs before the first start of the app.
#[test]
fn the_command_host_uses_the_language_of_the_app() {
    let home = Home::new();
    let paths = home.paths();
    std::fs::create_dir_all(&paths.app_support).unwrap();
    ryn_core::config::Settings::update(&paths, |settings| {
        settings.language = Some("de".to_owned());
        Ok(())
    })
    .unwrap();
    let libraries = home.json(&["libraries"]);
    home.host_pid();
    let id = libraries[0]["id"].as_str().unwrap();
    let refused = home.cli(&["library", "delete", id, "--yes"]);
    let message = String::from_utf8_lossy(&refused.stderr).into_owned();
    assert_eq!(libraries[0]["name"], "Meine Bibliothek", "{message}");
    assert!(message.contains("Die einzige Bibliothek"), "{message}");
}

/// The same behaviour with the app closed: a job of a command goes on after the command
/// ends, another command works while it runs, and `job wait` finds it.
#[test]
fn a_job_goes_on_after_its_command_and_other_commands_work_meanwhile() {
    let home = Home::new();
    let calibre = home.calibre();
    let calibre = calibre.to_str().unwrap();
    let job = home.json(&[
        "import",
        "calibre",
        calibre,
        "--new-library",
        "Imported",
        "--no-wait",
    ]);
    let id = job["id"]
        .as_u64()
        .unwrap_or_else(|| panic!("no job: {job}"));
    let books = home.json(&["books"]);
    assert!(books["total"].is_u64(), "{books}");
    let id_text = id.to_string();
    let done = home.json(&["job", "wait", &id_text]);
    assert_eq!(done["state"], "done", "{done}");
    let imported = home.json(&["books", "--library", "Imported"]);
    assert!(imported["total"].as_u64().unwrap() > 0, "{imported}");
}

/// Eight commands at one time with no app: each ends with status 0, and none fails with a
/// network error.
#[test]
fn eight_commands_at_one_time_work_without_an_app() {
    let home = Arc::new(Home::new());
    let runs: Vec<_> = (0..8)
        .map(|n| {
            let home = home.clone();
            std::thread::spawn(move || {
                let args: &[&str] = if n % 2 == 0 {
                    &["libraries"]
                } else {
                    &["books"]
                };
                home.cli(args)
            })
        })
        .collect();
    for run in runs {
        let output = run.join().unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{output:?}");
        assert!(!stderr.contains("\"network\""), "{stderr}");
    }
    // One command host holds the libraries; any other one exited.
    home.host_pid();
}

/// The command host stops by itself after its idle time without a command.
#[test]
fn the_command_host_stops_after_its_idle_time() {
    let home = Home::with_idle("2");
    let pid = home.host_pid();
    assert!(
        ends_within(pid, Duration::from_secs(5)),
        "the command host {pid} still runs"
    );
}

/// The app takes the libraries from the command host at once, with its running job: the
/// command host exits, and the job goes on with its ID in the app.
#[test]
fn the_app_takes_the_libraries_and_the_job_from_the_command_host() {
    // The import holds before its first book until the hand-over, so it cannot end in the
    // command host before the app takes it, whatever the load. Without the hold, the import
    // of the 8 sample books ended in the command host in a dry run of `tools/land`: "the
    // job JobId(1) is not in the app: []".
    let home = Home::holding_jobs();
    let calibre = home.calibre();
    let job = home.json(&[
        "import",
        "calibre",
        calibre.to_str().unwrap(),
        "--new-library",
        "Imported",
        "--no-wait",
    ]);
    let id = JobId(job["id"].as_u64().unwrap());
    let pid = home.host_pid();
    // The app: a core of the home, and the choice of the holder of `readwyn`.
    let core = Arc::new(
        ryn_core::Core::new(
            home.paths(),
            ryn_core::Services {
                clock: Arc::new(ryn_store::SystemClock),
                secrets: Arc::new(ryn_core::MemorySecrets::default()),
                http: Arc::new(ryn_http::FakeHttp::new()),
                metadata_sources: Vec::new(),
                sync_services: Vec::new(),
                dictionaries: ryn_dict::Dictionaries::default(),
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap(),
    );
    let identity = ryn_client::Identity {
        mac_id: core.device_id().to_owned(),
        mac_name: "Test".into(),
    };
    let host = ryn_client::host_of_this_mac(&core, &identity, &ryn_client::NoAgent).unwrap();
    let ryn_client::Host::InProcess(server) = host else {
        panic!("the app did not take the libraries");
    };
    assert!(
        ends_within(pid, Duration::from_secs(10)),
        "the command host {pid} still runs"
    );
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let jobs = core.jobs().unwrap();
        let job = jobs
            .iter()
            .find(|j| j.id == id)
            .unwrap_or_else(|| panic!("the job {id:?} is not in the app: {jobs:?}"));
        if job.state == JobState::Done {
            break;
        }
        assert_eq!(job.state, JobState::Running, "{job:?}");
        assert!(Instant::now() < deadline, "the job did not end: {job:?}");
        std::thread::sleep(Duration::from_millis(50));
    }
    // A command now reaches the app.
    let status = home.json(&["status"]);
    assert_eq!(status["holder"], "app", "{status}");
    server.release();
}

/// The command host opens no TCP port, also when `server.json` turns Readwyn server on.
#[test]
fn the_command_host_listens_on_no_tcp_port() {
    let home = Home::new();
    ryn_server::ServerConfig {
        enabled: true,
        port: 0,
        opds: true,
        opds_port: 0,
        ..ryn_server::ServerConfig::default()
    }
    .save(&home.paths().app_support)
    .unwrap();
    let pid = home.host_pid();
    let sockets = socket_inodes(pid);
    assert!(!sockets.is_empty(), "the command host has no socket");
    let listening = listening_tcp_inodes(pid);
    let open: Vec<&String> = sockets.iter().filter(|s| listening.contains(s)).collect();
    assert!(open.is_empty(), "the command host listens on TCP: {open:?}");
}

/// The help needs no library and no secret store, and starts no command host.
#[test]
fn the_help_runs_without_a_home_of_readwyn() {
    let home = Home::new();
    let output = home.cli(&["help"]);
    assert!(output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("readwyn-cli"),
        "{output:?}"
    );
    assert!(!home.path().join(".local").exists());
}

/// A wrong command line fails before the libraries open: the JSON of the error is the only
/// line of the standard error.
#[test]
fn a_wrong_command_line_fails_before_the_libraries_open() {
    let home = Home::new();
    let output = home.cli(&["nosuch"]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["kind"], "usage", "{error}");
    assert!(!home.path().join(".local").exists());
}

/// A completion of a command or a fixed value opens no library. A completion that needs the
/// libraries waits at most 1 s for them: here the command host must start first, and the
/// answer comes without the values. Once the command host runs, the values come.
#[test]
fn a_completion_waits_at_most_one_second_for_the_libraries() {
    let home = Home::new();
    let output = home.cli(&["__complete", "boo"]);
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(text.lines().any(|l| l.starts_with("books\t")), "{text}");
    assert!(!home.path().join(".local").exists());

    let start = Instant::now();
    let output = home.cli(&["__complete", "books", "--library", ""]);
    assert!(output.status.success(), "{output:?}");
    assert!(
        start.elapsed() < Duration::from_secs(3),
        "{:?}",
        start.elapsed()
    );

    // The command host runs now: the next completion has the name of the library.
    home.host_pid();
    let output = home.cli(&["__complete", "books", "--library", ""]);
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_eq!(text.lines().count(), 1, "{text}");
}

/// The program gives the variable to the completion, as to a command.
#[test]
fn a_completion_reads_the_library_of_the_variable() {
    let home = Home::new();
    home.json(&["library", "create", "Work"]);
    let file = home.path().join("emma.epub");
    let emma = ryn_fixtures::books::BookSpec::new("Emma", "Jane Austen");
    std::fs::write(&file, ryn_fixtures::books::epub(&emma)).unwrap();
    home.json(&["book", "add", "--library", "Work", file.to_str().unwrap()]);
    let books = |library| {
        let output = home.cli_with(library, &["__complete", "book", "show", ""]);
        assert!(output.status.success(), "{output:?}");
        String::from_utf8_lossy(&output.stdout).into_owned()
    };
    assert_eq!(books(Some("Work")), "1\tEmma\n");
    assert_eq!(books(None), "");
}

/// A new package replaces the program while the command host of the old one still runs. Then
/// `book open` starts the new program: Linux names the old one `readwyn (deleted)`.
#[test]
fn a_book_opens_in_the_app_that_a_new_package_installed() {
    let mut home = Home::new();
    let file = home.path().join("emma.epub");
    let emma = ryn_fixtures::books::BookSpec::new("Emma", "Jane Austen");
    std::fs::write(&file, ryn_fixtures::books::epub(&emma)).unwrap();
    let installed = home.path().join("readwyn");
    let built = std::mem::replace(&mut home.program, installed.clone());
    ryn_test_rules::script::copy(&built, &installed);
    let added = home.json(&["book", "add", file.to_str().unwrap()]);
    let book = added["added"][0].as_u64().unwrap().to_string();
    let pid = home.host_pid();

    // The new app writes what it gets, in place of a window.
    let opened = home.path().join("opened");
    let new = home.path().join("readwyn.new");
    let script = format!(
        "#!/bin/sh\nprintf '%s' \"$1\" > '{0}.part' && mv '{0}.part' '{0}'\n",
        opened.display()
    );
    ryn_test_rules::script::write(&new, &script);
    std::fs::rename(&new, &installed).unwrap();
    home.program = built;
    assert_eq!(home.host_pid(), pid);
    home.json(&["book", "open", &book]);
    let deadline = Instant::now() + Duration::from_secs(30);
    while !opened.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    let url = std::fs::read_to_string(&opened).expect("the app did not start");
    assert!(url.starts_with("readwyn://book/"), "{url}");
    assert!(url.ends_with(&format!("/{book}")), "{url}");
}
