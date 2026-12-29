//! Linux only: on macOS the command host reads the key of the server from the Keychain of the user,
//! not of the home.

#![cfg(target_os = "linux")]

use std::ffi::{CString, OsStr};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{JobId, JobState};
use ryn_core::config::Paths;
use serde_json::Value;

struct Home {
    dir: tempfile::TempDir,
    program: PathBuf,
    idle: &'static str,
    hold_jobs: bool,
    proxy: Option<String>,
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
            proxy: None,
        }
    }

    fn holding_jobs() -> Home {
        Home {
            dir: tempfile::tempdir().unwrap(),
            program: PathBuf::from(env!("CARGO_BIN_EXE_readwyn")),
            idle: "20",
            hold_jobs: true,
            proxy: None,
        }
    }

    fn path(&self) -> &Path {
        self.dir.path()
    }

    fn paths(&self) -> Paths {
        Paths::for_home(self.path())
    }

    fn cli(&self, args: &[&str]) -> Output {
        self.cli_with(None, args)
    }

    fn cli_with(
        &self,
        library: Option<&str>,
        args: &[impl AsRef<OsStr> + std::fmt::Debug],
    ) -> Output {
        let mut command = Command::new(&self.program);
        if self.hold_jobs {
            command.env(ryn_knobs::HOST_HOLD_JOBS.name(), "1");
        }
        if let Some(proxy) = &self.proxy {
            command.env("HTTPS_PROXY", proxy);
        }
        command
            .stdin(Stdio::null())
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
            );
        output_of(&mut command)
    }

    fn json(&self, args: &[&str]) -> Value {
        let output = self.cli(args);
        assert!(output.status.success(), "{args:?}: {output:?}");
        serde_json::from_slice(&output.stdout)
            .unwrap_or_else(|e| panic!("{args:?}: no JSON ({e}): {output:?}"))
    }

    fn host_pid(&self) -> u32 {
        let status = self.json(&["status"]);
        assert_eq!(status["holder"], "command-host", "{status}");
        u32::try_from(status["command_host_pid"].as_u64().unwrap()).unwrap()
    }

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

fn runs(pid: u32) -> bool {
    let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
        return false;
    };
    let state = stat
        .rsplit(')')
        .next()
        .and_then(|rest| rest.split_whitespace().next());
    state != Some("Z")
}

/// The output of a command that ends within a minute.
pub(crate) fn output_of(command: &mut Command) -> Output {
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let ended = ends_within(child.id(), Duration::from_secs(60));
    if !ended {
        let _ = child.kill();
    }
    let output = child.wait_with_output().unwrap();
    assert!(ended, "{command:?} did not end: {output:?}");
    output
}

fn ends_within(pid: u32, time: Duration) -> bool {
    // SAFETY: the call takes no pointer.
    let process = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) };
    if process < 0 {
        return !runs(pid);
    }
    // SAFETY: the kernel gave this descriptor, and nothing else owns it.
    let process = unsafe { OwnedFd::from_raw_fd(process as i32) };
    let mut end = libc::pollfd {
        fd: process.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: `end` is one entry that lives until the call returns.
    unsafe { libc::poll(&mut end, 1, time.as_millis() as i32) == 1 }
}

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

#[test]
fn a_command_starts_the_command_host_without_a_secret_service() {
    let home = Home::new();
    let libraries = home.json(&["libraries"]);
    assert_eq!(libraries.as_array().map(Vec::len), Some(1), "{libraries}");
    let pid = home.host_pid();
    assert!(runs(pid));
    assert_ne!(pid, std::process::id());
    assert_eq!(home.host_pid(), pid);
    let stopped = home.json(&["host", "stop"]);
    assert_eq!(stopped["stopped"], pid, "{stopped}");
    assert!(ends_within(pid, Duration::from_secs(10)));
    assert_eq!(home.json(&["host", "stop"])["stopped"], Value::Null);
}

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
    home.host_pid();
}

#[test]
fn the_command_host_stops_after_its_idle_time() {
    let home = Home::with_idle("1");
    let calibre = home.calibre();
    let import = home.json(&["import", "calibre", calibre.to_str().unwrap()]);
    assert_eq!(import["state"], "done", "{import}");
    let pid = home.host_pid();
    assert!(
        ends_within(pid, Duration::from_secs(5)),
        "the command host {pid} still runs, with only an ended job"
    );
}

#[test]
fn the_app_takes_the_libraries_and_the_job_from_the_command_host() {
    // The import holds until the hand-over: else it can end in the command host before the app
    // takes it.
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
    let status = home.json(&["status"]);
    assert_eq!(status["holder"], "app", "{status}");
    server.release();
}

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

#[test]
fn a_wrong_command_line_fails_before_the_libraries_open() {
    let home = Home::new();
    let output = home.cli(&["nosuch"]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["kind"], "usage", "{error}");
    assert!(!home.path().join(".local").exists());
}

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

    home.host_pid();
    let output = home.cli(&["__complete", "books", "--library", ""]);
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_eq!(text.lines().count(), 1, "{text}");
}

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

fn add_emma(home: &Home) -> String {
    let file = home.path().join("emma.epub");
    let emma = ryn_fixtures::books::BookSpec::new("Emma", "Jane Austen");
    std::fs::write(&file, ryn_fixtures::books::epub(&emma)).unwrap();
    let added = home.json(&["book", "add", file.to_str().unwrap()]);
    added["added"][0].as_u64().unwrap().to_string()
}

#[test]
fn a_file_name_that_is_not_unicode_gives_an_error_and_the_other_books_are_added() {
    let home = Home::new();
    let [emma, persuasion] = ["Emma", "Persuasion"].map(|title| {
        let file = home.path().join(format!("{title}.epub"));
        let book = ryn_fixtures::books::BookSpec::new(title, "Jane Austen");
        std::fs::write(&file, ryn_fixtures::books::epub(&book)).unwrap();
        file
    });
    let cafe = home.path().join(OsStr::from_bytes(b"caf\xe9.epub"));
    std::fs::copy(&emma, &cafe).unwrap();
    let add = [OsStr::new("book"), OsStr::new("add")];

    let output = home.cli_with(
        None,
        &[
            &add[..],
            &[cafe.as_ref(), emma.as_ref(), persuasion.as_ref()],
        ]
        .concat(),
    );
    assert!(output.status.success(), "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        report["added"].as_array().map(Vec::len),
        Some(2),
        "{report}"
    );
    assert_eq!(
        report["failed"].as_array().map(Vec::len),
        Some(1),
        "{report}"
    );
    let error = report["failed"][0]["error"].as_str().unwrap();
    assert!(error.contains("caf\\xE9.epub"), "{error}");

    let library_of = |option| {
        let words: [&OsStr; 4] = [
            OsStr::new(option),
            cafe.as_ref(),
            emma.as_ref(),
            persuasion.as_ref(),
        ];
        [&add[..], &words].concat()
    };
    for args in [
        [&add[..], &[cafe.as_ref()]].concat(),
        library_of("--library"),
        library_of("-l"),
        vec![OsStr::new("books"), OsStr::new("--search"), cafe.as_ref()],
    ] {
        let output = home.cli_with(None, &args);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        let error: Value = serde_json::from_slice(&output.stderr).unwrap();
        assert_eq!(error["error"]["kind"], "usage", "{error}");
        let message = error["error"]["message"].as_str().unwrap();
        assert!(message.contains("caf\\xE9.epub"), "{message}");
    }

    let complete = [&[OsStr::new("__complete")], &add[..], &[cafe.as_ref()]].concat();
    let output = home.cli_with(None, &complete);
    assert!(output.status.success(), "{output:?}");
}

struct Installed {
    folder: tempfile::TempDir,
    program: PathBuf,
}

impl Installed {
    /// In the folder of the build: a hard link needs the file system of the built program.
    fn new() -> Installed {
        let folder = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let program = folder.path().join("readwyn");
        std::fs::hard_link(env!("CARGO_BIN_EXE_readwyn"), &program).unwrap();
        Installed { folder, program }
    }

    /// The answer gives the arguments of the first start of the new program.
    fn replace_with_a_recorder(&self) -> impl FnOnce() -> String {
        let new = self.folder.path().join("new");
        let started = self.folder.path().join("started");
        let pipe = CString::new(started.as_os_str().as_bytes()).unwrap();
        // SAFETY: the path lives until the call returns.
        assert_eq!(unsafe { libc::mkfifo(pipe.as_ptr(), 0o600) }, 0);
        let script = format!("#!/bin/sh\nprintf '%s' \"$*\" > '{}'\n", started.display());
        ryn_test_rules::script::write(&new, &script);
        std::fs::rename(&new, &self.program).unwrap();
        let (said, arguments) = std::sync::mpsc::channel();
        std::thread::spawn(move || said.send(std::fs::read_to_string(started).unwrap()));
        move || {
            arguments
                .recv_timeout(Duration::from_secs(30))
                .expect("the app did not start")
        }
    }
}

#[test]
fn a_book_opens_in_the_app_that_a_new_package_installed() {
    let mut home = Home::new();
    let installed = Installed::new();
    let built = std::mem::replace(&mut home.program, installed.program.clone());
    let book = add_emma(&home);
    let pid = home.host_pid();

    let arguments_of_the_start = installed.replace_with_a_recorder();
    home.program = built;
    assert_eq!(home.host_pid(), pid);
    home.json(&["book", "open", &book]);
    let url = arguments_of_the_start();
    assert!(url.starts_with("readwyn://book/"), "{url}");
    assert!(url.ends_with(&format!("/{book}")), "{url}");
}

struct BackgroundServer(std::process::Child);

impl BackgroundServer {
    fn start(home: &Home, program: &Path) -> BackgroundServer {
        let child = Command::new(program)
            .arg("--server")
            .env("HOME", home.path())
            .env_remove("XDG_DATA_HOME")
            .env_remove("XDG_CACHE_HOME")
            .env_remove("XDG_CONFIG_HOME")
            .env(
                "DBUS_SESSION_BUS_ADDRESS",
                "unix:path=/nonexistent/readwyn-test-bus",
            )
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        BackgroundServer(child)
    }
}

impl Drop for BackgroundServer {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn the_background_server_starts_the_app_with_the_book() {
    let home = Home::new();
    let book = add_emma(&home);
    home.json(&["host", "stop"]);
    ryn_server::ServerConfig {
        enabled: true,
        port: 0,
        ..ryn_server::ServerConfig::default()
    }
    .save(&home.paths().app_support)
    .unwrap();
    let installed = Installed::new();
    let _server = BackgroundServer::start(&home, &installed.program);
    let socket = ryn_server::socket_path(&home.paths().app_support);
    let deadline = Instant::now() + Duration::from_secs(30);
    while std::os::unix::net::UnixStream::connect(&socket).is_err() {
        assert!(Instant::now() < deadline, "the background server is off");
        std::thread::sleep(Duration::from_millis(5));
    }

    let arguments_of_the_start = installed.replace_with_a_recorder();
    let status = home.json(&["status"]);
    assert_eq!(status["holder"], "app", "{status}");
    home.json(&["book", "open", &book]);
    let arguments = arguments_of_the_start();
    assert!(
        arguments.starts_with("--open readwyn://book/"),
        "{arguments}"
    );
    assert!(arguments.ends_with(&format!("/{book}")), "{arguments}");
}

const WORDNET: &str = "Open English WordNet";

fn silent_proxy() -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        let connections: Vec<_> = listener.incoming().collect();
        drop(connections);
    });
    format!("http://{address}")
}

fn downloads_of(home: &Home) -> Vec<u32> {
    let home = format!("HOME={}\0", home.path().display());
    std::fs::read_dir("/proc")
        .unwrap()
        .flatten()
        .filter_map(|process| {
            let pid: u32 = process.file_name().to_str()?.parse().ok()?;
            let words = std::fs::read_to_string(process.path().join("cmdline")).ok()?;
            let variables = std::fs::read(process.path().join("environ")).ok()?;
            let of_home = String::from_utf8_lossy(&variables).contains(&home);
            (of_home && words.contains("dictionary\0download\0")).then_some(pid)
        })
        .collect()
}

fn state_of_wordnet(home: &Home) -> Value {
    let all = home.json(&["dictionaries"]);
    let all = all.as_array().unwrap();
    all.iter().find(|d| d["name"] == WORDNET).unwrap()["state"].clone()
}

#[test]
fn a_download_goes_on_after_its_command_until_dictionary_stop() {
    for (option, code) in [(&["--no-wait"][..], 0), (&["--timeout", "1"], 6)] {
        let mut home = Home::new();
        home.proxy = Some(silent_proxy());
        let mut args = vec!["dictionary", "download", WORDNET];
        args.extend(option);
        let output = home.cli(&args);
        assert_eq!(output.status.code(), Some(code), "{output:?}");
        let state = state_of_wordnet(&home);
        assert!(state["downloading"].is_object(), "{option:?}: {state}");
        let running = downloads_of(&home);
        assert_eq!(running.len(), 1, "{running:?}");

        home.json(&["dictionary", "stop", WORDNET]);
        assert_eq!(state_of_wordnet(&home), "not-downloaded");
        assert!(ends_within(running[0], Duration::from_secs(10)));
    }
}

#[test]
fn a_command_that_leaves_its_work_gives_the_error_of_the_start() {
    let home = Home::new();
    let book = add_emma(&home);
    let output = home.cli(&["audiobook", "create", &book, "--no-wait"]);
    let waited = home.cli(&["audiobook", "create", &book]);
    assert_eq!(output.status.code(), waited.status.code());
    assert_ne!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(output.stderr, waited.stderr);
}

#[test]
fn an_ended_job_and_what_it_found_wait_for_a_later_command_host() {
    let mut home = Home::new();
    let refused = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    home.proxy = Some(format!("http://{}", refused.local_addr().unwrap()));
    drop(refused);
    let calibre = home.calibre();
    let import = home.json(&["import", "calibre", calibre.to_str().unwrap()]);
    assert_eq!(import["state"], "done", "{import}");
    let book = add_emma(&home);
    let fetch = home.cli(&["details", "fetch", &book]);
    assert!(!fetch.status.success(), "{fetch:?}");
    let first = home.host_pid();
    let jobs = home.json(&["jobs"]);
    let fetch_id = import["id"].as_u64().unwrap() + 1;
    let found = home.json(&["details", "found", &fetch_id.to_string()]);
    home.json(&["host", "stop"]);
    assert!(ends_within(first, Duration::from_secs(20)));

    assert_eq!(home.json(&["jobs"]), jobs);
    assert_ne!(home.host_pid(), first);
    let import_id = import["id"].as_u64().unwrap().to_string();
    assert_eq!(home.json(&["job", "wait", &import_id]), import);
    let waited = home.cli(&["job", "wait", &fetch_id.to_string()]);
    assert_eq!(waited.stderr, fetch.stderr);
    assert_eq!(
        home.json(&["details", "found", &fetch_id.to_string()]),
        found
    );
}
