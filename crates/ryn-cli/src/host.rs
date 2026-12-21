//! The command host: the process `readwyn --cli-host` that holds the libraries for the
//! commands while no app and no background server runs (`docs/engine/cli.md`, "The command
//! host").
//!
//! A command never holds the libraries itself. It connects to the process that holds them
//! ([`Finder`]): the app, the background server, or the command host. If no process holds
//! them, it starts the command host and connects to it. So two commands at one time work,
//! and the job of a command goes on after the command ends.
//!
//! The command host serves the Unix socket only ([`Server::for_command_host`]). It stops
//! after [`IDLE`] without a connection, a call, or a running job, when the app or the
//! background server asks for the libraries, and on `readwyn-cli host stop`. Before it gives
//! up the libraries, it drains ([`Server::drain`]) and hands its running jobs over
//! (`docs/engine/server.md`, "Which process holds the libraries").

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

use ryn_api::calls::{LibraryCalls, ServerCalls};
use ryn_api::{ApiError, ApiResult, JobState};
use ryn_client::{Agent, Identity, Wired};
use ryn_core::Core;
use ryn_server::{LibraryLock, Server, ServerConfig};

/// The argument that runs the program as the command host.
pub const ARG: &str = "--cli-host";

/// The time without a connection, a call, or a running job after which the command host
/// stops. `READWYN_HOST_IDLE` (seconds) changes it.
pub const IDLE: Duration = Duration::from_secs(120);

/// The shortest and the longest idle time that `READWYN_HOST_IDLE` can give: a command must
/// have the time to connect, and no command host may run on for ever.
const IDLE_RANGE: (u64, u64) = (1, 3600);

/// How long a command waits for the socket of the command host that it started.
const START_WAIT: Duration = Duration::from_secs(20);

/// How long a new command host waits for the lock of the libraries: a holder that gives
/// them up (an idle command host that drains) releases the lock within this time.
const LOCK_WAIT: Duration = Duration::from_secs(5);

/// How long the command host waits for its open connections to close after it released
/// the libraries. A command that gets the error of the release connects to the next holder
/// and closes its connection.
const CLOSE_WAIT: Duration = Duration::from_secs(5);

/// The log of the command host in the app folder. The command host that takes the libraries
/// writes it again; a command host that exits before it adds its lines at the end. Its
/// standard error goes to nothing, so a command reads the reason of a failed start here.
const LOG: &str = "cli-host.log";

/// True if the program runs as the command host: its first argument is [`ARG`].
pub fn wanted(args: &[String]) -> bool {
    args.get(1).is_some_and(|arg| arg == ARG)
}

/// Which process holds the libraries for a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Holder {
    /// The app or the background server.
    #[default]
    App,
    /// The command host, with its process ID.
    CommandHost(u32),
}

impl Holder {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Holder::App => "app",
            Holder::CommandHost(_) => "command-host",
        }
    }

    pub(crate) fn pid(self) -> Option<u32> {
        match self {
            Holder::App => None,
            Holder::CommandHost(pid) => Some(pid),
        }
    }

    /// The holder that `wired` reaches.
    pub(crate) fn of(wired: &Wired) -> Holder {
        match wired.server_status() {
            Ok(status) => status.command_host.map_or(Holder::App, Holder::CommandHost),
            Err(_) => Holder::App,
        }
    }
}

/// The program of the command host: the program of this command. A command never looks a
/// name up on the `PATH`: another program there could take the place of Readwyn.
pub(crate) fn program() -> ApiResult<PathBuf> {
    std::env::current_exe()
        .map_err(|e| ApiError::other(format!("cannot find the program of readwyn-cli: {e}")))
}

/// The command that starts the command host: `program` with [`ARG`] and nothing else. The
/// command host detaches from the command: its own session and process group on Linux and
/// macOS, `DETACHED_PROCESS` and `CREATE_NEW_PROCESS_GROUP` on Windows. Its standard input,
/// output, and error go to nothing. On Linux and macOS, it runs in `/` and closes every
/// other file that it got from the command at `exec`: it keeps no volume of the command
/// busy, and no pipe of a script open. On Windows, it runs in the folder of the program.
pub(crate) fn start_command(program: &Path) -> std::process::Command {
    let mut command = std::process::Command::new(program);
    command
        .arg(ARG)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    // The command host keeps no folder of the command busy: on Windows, it runs in the
    // folder of the program.
    #[cfg(windows)]
    if let Some(folder) = program.parent() {
        command.current_dir(folder);
    }
    detach(&mut command);
    command
}

#[cfg(unix)]
fn detach(command: &mut std::process::Command) {
    use std::os::unix::process::CommandExt;
    command.current_dir("/");
    // SAFETY: `setsid`, `close_range`, `getdtablesize`, and `fcntl` are async-signal-safe,
    // and the closure touches no memory of the parent: it runs in the child between `fork`
    // and `exec`.
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            close_inherited_files();
            Ok(())
        });
    }
}

/// Marks each file descriptor from 3 up to close at `exec`. The standard input, output, and
/// error are 0 to 2. The descriptors stay open until `exec`: the pipe through which the
/// standard library reports a failed `exec` to the command still works.
#[cfg(unix)]
unsafe fn close_inherited_files() {
    #[cfg(target_os = "linux")]
    {
        // SAFETY: a plain system call with no pointer.
        let marked = unsafe {
            libc::syscall(
                libc::SYS_close_range,
                3u32,
                u32::MAX,
                libc::CLOSE_RANGE_CLOEXEC,
            )
        };
        if marked == 0 {
            return;
        }
    }
    // SAFETY: plain calls with no pointer.
    let last = unsafe { libc::getdtablesize() }.clamp(3, 65_536);
    for fd in 3..last {
        unsafe { libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) };
    }
}

#[cfg(windows)]
fn detach(command: &mut std::process::Command) {
    use std::os::windows::process::CommandExt;
    /// `DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP`: the command host runs on after the
    /// command and its console end.
    const DETACHED: u32 = 0x0000_0008 | 0x0000_0200;
    command.creation_flags(DETACHED);
}

#[cfg(not(any(unix, windows)))]
fn detach(_: &mut std::process::Command) {}

/// On Windows, a new process gets every inheritable handle of its parent, whatever its
/// standard handles are: the standard library gives no list of the handles to inherit. So the
/// command makes its standard input, output, and error not inheritable before it starts the
/// command host. Else the command host would keep the pipe of a script open, and
/// `readwyn-cli books | jq` would wait for the command host to end. The command itself still
/// uses its handles.
#[cfg(windows)]
pub(crate) fn keep_standard_handles() {
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::Foundation::{
        HANDLE, HANDLE_FLAG_INHERIT, HANDLE_FLAGS, SetHandleInformation,
    };
    let handles = [
        std::io::stdin().as_raw_handle(),
        std::io::stdout().as_raw_handle(),
        std::io::stderr().as_raw_handle(),
    ];
    for raw in handles {
        if raw.is_null() {
            continue;
        }
        // SAFETY: a handle of this process. The call changes only its flag of inheritance; a
        // handle of the console, which has no such flag, gives an error that changes nothing.
        let _ =
            unsafe { SetHandleInformation(HANDLE(raw), HANDLE_FLAG_INHERIT.0, HANDLE_FLAGS(0)) };
    }
}

/// Starts the command host and lets it run on alone.
fn start() -> ApiResult<()> {
    let program = program()?;
    #[cfg(windows)]
    keep_standard_handles();
    let mut child = start_command(&program).spawn().map_err(|e| {
        ApiError::other(format!(
            "cannot start the command host {}: {e}",
            program.display()
        ))
    })?;
    // A command that runs long (a wait for a job) would keep a command host that ended as
    // a zombie: a thread reaps it.
    let _ = std::thread::Builder::new()
        .name("ryn-cli-host-reaper".into())
        .spawn(move || child.wait());
    Ok(())
}

/// True if no process holds the lock of the libraries now. The lock goes at once.
fn lock_is_free(app_support: &Path) -> ApiResult<bool> {
    Ok(LibraryLock::try_take(app_support)?.is_some())
}

/// The last line of the log of the command host, if any.
fn last_log_line(app_support: &Path) -> Option<String> {
    let text = std::fs::read_to_string(app_support.join(LOG)).ok()?;
    text.lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .map(str::to_owned)
}

/// Finds the process that holds the libraries for a command, and starts the command host
/// if no process holds them.
#[derive(Clone)]
pub(crate) struct Finder {
    pub core: Arc<Core>,
    pub identity: Identity,
    pub agent: Arc<dyn Agent>,
}

impl Finder {
    /// The process that holds the libraries, through its socket.
    ///
    /// - If the app, the background server, or a command host runs, its socket answers.
    /// - With Readwyn server on, the background server may still start (at login): the
    ///   command waits for its socket as the app does (`ryn_client::host_of_this_mac`).
    /// - If the lock of the libraries is free, the command starts the command host, and
    ///   waits up to 20 s for its socket. If two commands start a command host, one takes
    ///   the libraries and the other exits.
    /// - If another process holds the lock without a socket, it is starting, or it gives the
    ///   libraries up: the command waits for the next socket.
    pub fn find(&self) -> ApiResult<Arc<Wired>> {
        let app_support = self.core.paths().app_support.clone();
        let enabled = ServerConfig::load(&app_support).enabled;
        let login_wait = match (enabled, enabled && self.agent.is_loaded()) {
            (true, true) => Duration::from_secs(20),
            (true, false) => Duration::from_secs(5),
            _ => Duration::ZERO,
        };
        let start_after = Instant::now() + login_wait;
        let give_up = start_after + START_WAIT;
        let mut started: Option<Instant> = None;
        loop {
            if let Some(wired) = ryn_client::running_server(&self.core, &self.identity) {
                return Ok(wired);
            }
            let now = Instant::now();
            // A command host that this command started needs a moment to take the lock.
            let may_start = started.is_none_or(|at| at.elapsed() >= Duration::from_secs(3));
            if now >= start_after && may_start && lock_is_free(&app_support)? {
                start()?;
                started = Some(now);
            }
            if now >= give_up {
                let reason = match (started, last_log_line(&app_support)) {
                    (Some(_), Some(line)) => format!(
                        "the command host did not open its socket within {} s: {line}",
                        START_WAIT.as_secs()
                    ),
                    (Some(_), None) => format!(
                        "the command host did not open its socket within {} s",
                        START_WAIT.as_secs()
                    ),
                    (None, _) => format!(
                        "another process holds the libraries and did not open its socket within {} s",
                        START_WAIT.as_secs()
                    ),
                };
                return Err(ApiError::other(reason));
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

/// The idle time of the command host: the knob `READWYN_HOST_IDLE` ([`ryn_knobs::HOST_IDLE`])
/// in seconds, else [`IDLE`]. The value goes into [`IDLE_RANGE`].
pub(crate) fn idle_time(value: Option<&str>) -> Duration {
    value
        .and_then(|text| text.trim().parse::<u64>().ok())
        .map_or(IDLE, |seconds| {
            Duration::from_secs(seconds.clamp(IDLE_RANGE.0, IDLE_RANGE.1))
        })
}

/// Why the command host stops.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Stop {
    /// The idle time passed.
    Idle,
    /// `StopServer`: the app, the background server, or `host stop` asks for the libraries.
    Asked,
    /// `ShowUrls` of `book open`: the app starts with these URLs.
    Show(Vec<String>),
}

/// The request to stop, set by a call of the server and read by the loop of the host.
#[derive(Default)]
struct StopRequest {
    stop: Mutex<Option<Stop>>,
    wake: Condvar,
}

impl StopRequest {
    fn ask(&self, stop: Stop) {
        if let Ok(mut current) = self.stop.lock() {
            current.get_or_insert(stop);
        }
        self.wake.notify_all();
    }

    fn wait(&self, time: Duration) -> Option<Stop> {
        let current = self.stop.lock().ok()?;
        let (current, _) = self.wake.wait_timeout(current, time).ok()?;
        current.clone()
    }
}

/// The log of the command host ([`LOG`]). Until the command host holds the libraries, the
/// lines wait in memory: a command host that exits then adds them at the end of the log, and
/// so never cuts the log of the command host that holds the libraries.
struct Log {
    path: PathBuf,
    file: Option<std::fs::File>,
    waiting: Vec<String>,
}

impl Log {
    fn new(app_support: &Path) -> Log {
        Log {
            path: app_support.join(LOG),
            file: None,
            waiting: Vec::new(),
        }
    }

    /// The command host holds the libraries: the log starts again with the waiting lines.
    fn hold(&mut self) {
        if let Some(folder) = self.path.parent() {
            let _ = std::fs::create_dir_all(folder);
        }
        let _ = std::fs::File::create(&self.path);
        self.file = Self::append(&self.path);
        self.flush();
    }

    fn append(path: &Path) -> Option<std::fs::File> {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .ok()
    }

    fn flush(&mut self) {
        if let Some(file) = &mut self.file {
            for line in self.waiting.drain(..) {
                let _ = writeln!(file, "{line}");
            }
        }
    }

    fn line(&mut self, text: &str) {
        self.waiting
            .push(format!("{} {text}", ryn_api::Timestamp::now().to_rfc3339()));
        self.flush();
    }
}

impl Drop for Log {
    fn drop(&mut self) {
        if self.file.is_none() && !self.waiting.is_empty() {
            if let Some(folder) = self.path.parent() {
                let _ = std::fs::create_dir_all(folder);
            }
            self.file = Self::append(&self.path);
            self.flush();
        }
    }
}

/// Runs the command host until it stops, and returns its exit status.
pub fn run(home: &Path) -> i32 {
    let paths = ryn_core::config::Paths::for_home(home);
    let mut log = Log::new(&paths.app_support);
    log.line(&format!(
        "readwyn --cli-host starts, process {}",
        std::process::id()
    ));
    let core = match Core::production(home) {
        Ok(core) => Arc::new(core),
        Err(error) => {
            log.line(&format!("the command host cannot start: {error}"));
            return 1;
        }
    };
    if ryn_knobs::HOST_HOLD_JOBS.var_os().is_some() {
        core.hold_jobs(true);
    }
    let identity = Identity {
        mac_id: core.device_id().to_owned(),
        mac_name: ryn_server::config::mac_name(),
    };
    let lock = match take_lock(&core, &identity, &mut log) {
        Some(lock) => lock,
        None => return 0,
    };
    log.hold();
    let server = match Server::for_command_host(
        core.clone(),
        Arc::new(ryn_store::SystemClock),
        lock,
        ryn_server::config::mac_name(),
    ) {
        Ok(server) => server,
        Err(error) => {
            log.line(&format!(
                "the command host cannot hold the libraries: {error}"
            ));
            return 1;
        }
    };
    let request = Arc::new(StopRequest::default());
    server.set_on_stop({
        let request = request.clone();
        move || request.ask(Stop::Asked)
    });
    server.set_on_show({
        let request = request.clone();
        move |urls: &[String]| request.ask(Stop::Show(urls.to_vec()))
    });
    if let Err(error) = server.start() {
        log.line(&format!("the command host cannot open its socket: {error}"));
        server.release();
        return 1;
    }
    log.line("the command host holds the libraries");
    let idle = idle_time(ryn_knobs::HOST_IDLE.var().as_deref());
    let stop = serve(&server, &core, &request, idle);
    log.line(&format!("the command host stops: {stop:?}"));
    // The drain ends the calls that run, the release hands the running jobs to the next
    // holder, and the lock goes.
    server.release();
    if let Stop::Show(urls) = &stop
        && let Err(error) = crate::start_app(urls)
    {
        log.line(&format!("the command host cannot start the app: {error}"));
    }
    // A command that got the error of the release connects to the next holder and closes
    // its connection: the process waits for that, so that it ends no connection with a call
    // in it.
    let deadline = Instant::now() + CLOSE_WAIT;
    while server.activity().connections > 0 && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    0
}

/// Takes the lock of the libraries. `None` if another process holds them: a holder with a
/// socket, or a holder that keeps the lock longer than [`LOCK_WAIT`].
fn take_lock(core: &Arc<Core>, identity: &Identity, log: &mut Log) -> Option<LibraryLock> {
    let app_support = core.paths().app_support.clone();
    let deadline = Instant::now() + LOCK_WAIT;
    loop {
        match LibraryLock::try_take(&app_support) {
            Ok(Some(lock)) => return Some(lock),
            Ok(None) => {}
            Err(error) => {
                log.line(&format!(
                    "the command host cannot take the libraries: {error}"
                ));
                return None;
            }
        }
        if ryn_client::running_server(core, identity).is_some() {
            log.line("another process holds the libraries: the command host exits");
            return None;
        }
        if Instant::now() >= deadline {
            log.line(
                "another process holds the libraries without a socket: the command host exits",
            );
            return None;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Serves until a stop: the idle time without a connection, a call, or a running job, or a
/// request of a call.
fn serve(server: &Server, core: &Core, request: &StopRequest, idle: Duration) -> Stop {
    let mut busy_at = Instant::now();
    loop {
        if let Some(stop) = request.wait(Duration::from_millis(100)) {
            return stop;
        }
        let activity = server.activity();
        let job_runs = core
            .jobs()
            .is_ok_and(|jobs| jobs.iter().any(|job| job.state == JobState::Running));
        if activity.connections > 0 || activity.calls > 0 || job_runs {
            busy_at = Instant::now();
            continue;
        }
        if busy_at.elapsed() >= idle && activity.quiet >= idle {
            return Stop::Idle;
        }
    }
}

/// Stops the command host, if it holds the libraries. Returns its process ID, or `None` if
/// the app holds them or no process does. It starts no command host.
pub(crate) fn stop(core: &Arc<Core>, identity: &Identity) -> ApiResult<Option<u32>> {
    let Some(wired) = ryn_client::running_server(core, identity) else {
        return Ok(None);
    };
    let Holder::CommandHost(pid) = Holder::of(&wired) else {
        return Ok(None);
    };
    wired.stop_command_host(pid)?;
    wired.pool().close();
    // The command host releases the libraries before the command ends: the next command
    // finds them free.
    let app_support = core.paths().app_support.clone();
    let deadline = Instant::now() + Duration::from_secs(20);
    while !lock_is_free(&app_support)? {
        if Instant::now() >= deadline {
            return Err(ApiError::other(format!(
                "the command host {pid} did not give up the libraries within 20 s"
            )));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(Some(pid))
}

#[cfg(test)]
#[path = "host_tests.rs"]
mod tests;
