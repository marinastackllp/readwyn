//! The panic hook of the app and of the background server, and the reports of the panics
//! that close them. `docs/storage.md`, "Crash reports", gives the files of the folder.
//!
//! The rule: a panic closes the process if it happens on the main thread, or if the process
//! aborts on the thread of the panic within [`ABORT_WINDOW`] seconds after it (the runtime
//! aborts after a panic that reaches a callback of the system, for example on a thread of the
//! background executor of GPUI). Only such a panic writes a report. Another panic ends at a
//! `catch_unwind` (the background work of `ryn-core`) or ends only its own thread: the
//! process keeps running.
//!
//! - The runtime aborts after a panic that reaches a callback of the system. On a thread of
//!   the background executor of GPUI (libdispatch), and in a callback of AppKit on the main
//!   thread, the panic does not unwind: the runtime finds no frame that catches it and prints
//!   "fatal runtime error: failed to initiate panic, error 3, aborting". The hook runs once,
//!   before the abort, and no second panic follows. After a panic that reaches an
//!   `extern "C"` function, it aborts with "panic in a function that cannot unwind".
//! - The hook writes the report of a panic on the main thread at once. For a panic on
//!   another thread, the hook keeps the text of the report in a fixed buffer. If the process
//!   aborts on that thread, the handler of `SIGABRT` writes the buffer to the report file.
//!   The handler calls only `open`, `write`, and `close`.
//! - On Windows, the abort of Rust uses `__fastfail`, which runs no handler. For a panic on
//!   another thread, the hook therefore writes the report at once, as `<report>.pending`. If
//!   the process still runs 6 s later ([`ABORT_WINDOW`] and 1 s), the panic did not close it,
//!   and the hook deletes the file. When the app or the background server starts, it makes
//!   each pending file of a process that no longer runs a report.
//! - The hook calls the hook before it, so the panic still prints to the standard error.
//! - Known limit: if a `catch_unwind` on the main thread catches a panic, the hook still
//!   writes a report. The `catch_unwind` of the background work of `ryn-core` runs on the
//!   threads of the background work. The `catch_unwind` of the open of a book and of the
//!   build of a chapter (`reader_step` in `crates/ryn-reading/src/reader.rs`) runs on the thread
//!   of the call. If that thread is the main thread, a panic of the reader writes a report,
//!   and the process keeps running.

use std::backtrace::Backtrace;
use std::cell::RefCell;
use std::fmt::{self, Write as _};
use std::fs;
use std::io;
use std::path::Path;
use std::sync::OnceLock;
use std::thread::ThreadId;

use ryn_api::{ApiError, ApiResult, CrashReport, ErrorKind};

use ryn_host::config::Paths;

/// The most bytes of the message of a panic in a report.
pub(crate) const MESSAGE_LIMIT: usize = 4096;
/// The most bytes of the backtrace of a panic in a report.
pub(crate) const BACKTRACE_LIMIT: usize = 64 * 1024;
/// The reports that a dismissal keeps: the newest ones.
pub(crate) const KEPT_REPORTS: usize = 20;
/// The file that names the newest report that the user dismissed.
const DISMISSED: &str = "dismissed";
const PREFIX: &str = "readwyn-";
const SUFFIX: &str = ".txt";
/// The end of the name of a pending report on Windows (`abort::stash`).
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
const PENDING: &str = ".pending";
const CUT: &str = "\n[cut]";

/// What a report tells about the process, read once when the hook is installed.
#[derive(Debug, Clone)]
pub struct About {
    /// `app` or `server`.
    pub process: &'static str,
    /// The version of the app, for example `0.1.0`.
    pub version: &'static str,
    /// `CFBundleVersion` of the bundle, if the process runs from a bundle.
    pub build: Option<String>,
    /// The binary in memory, for `atos` (`docs/build-and-test.md`, "Crash reports").
    pub image: Option<Image>,
}

/// The main binary of the process in memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Image {
    /// The address of its Mach-O header: the `-l` of `atos`.
    pub load_address: u64,
    /// `LC_UUID`: the UUID of its dSYM (`dwarfdump --uuid`).
    pub uuid: Option<[u8; 16]>,
}

/// One panic, as the hook saw it.
pub(crate) struct Panic {
    /// At most [`MESSAGE_LIMIT`] bytes. A cut message ends with `…`.
    pub message: String,
    /// `file:line:column`.
    pub location: String,
    pub thread: String,
    /// Seconds since the Unix epoch.
    pub time: i64,
    pub backtrace: Backtrace,
}

impl Panic {
    pub fn new(
        message: &str,
        location: String,
        thread: String,
        time: i64,
        backtrace: Backtrace,
    ) -> Panic {
        let message = if message.len() <= MESSAGE_LIMIT {
            message.to_owned()
        } else {
            let mut end = MESSAGE_LIMIT - '…'.len_utf8();
            while !message.is_char_boundary(end) {
                end -= 1;
            }
            let mut cut = message.get(..end).unwrap_or_default().to_owned();
            cut.push('…');
            cut
        };
        Panic {
            message,
            location,
            thread,
            time,
            backtrace,
        }
    }
}

/// A panic on another thread closes the process only if the process aborts on that thread
/// within this many seconds after the panic.
pub(crate) const ABORT_WINDOW: i64 = 5;

/// True if an abort on `thread` at `now` closes the process because of the panic on
/// `panic_thread` at `panic_at` (seconds of the monotonic clock).
pub fn abort_follows(panic_thread: usize, panic_at: i64, thread: usize, now: i64) -> bool {
    panic_thread == thread && (panic_at..=panic_at.saturating_add(ABORT_WINDOW)).contains(&now)
}

/// Installs the panic hook. The hook writes a report of each panic that closes the process
/// into the folder of the reports, then calls the hook before it, which prints the panic.
/// Call it on the main thread, before any other thread starts. `crates/ryn-app/src/main.rs`
/// calls it at the start of the app and of the background server (`readwyn --server`), and
/// the next start shows the report ([`pending`]).
pub fn install(paths: &Paths, about: About) {
    let folder = paths.crash_reports_folder();
    #[cfg(windows)]
    abort::promote(&folder);
    abort::prepare();
    let main = std::thread::current().id();
    let earlier_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        on_panic(&folder, &about, main, info);
        earlier_hook(info);
    }));
}

thread_local! {
    /// The last panic of this thread. A second panic often follows it on the same thread
    /// (a panic that cannot unwind out of a callback), and the report then gives both.
    static EARLIER: RefCell<Option<Panic>> = const { RefCell::new(None) };
}

/// The name of the report of the main thread of this process: the time of its first report.
/// A later panic of the main thread writes the same file again.
static REPORT_NAME: OnceLock<String> = OnceLock::new();

/// The body of the hook. It must not panic: a panic in the hook aborts at once.
fn on_panic(folder: &Path, about: &About, main: ThreadId, info: &std::panic::PanicHookInfo<'_>) {
    let current = std::thread::current();
    let thread = match current.name() {
        Some(name) => name.to_owned(),
        None => format!("{:?}", current.id()),
    };
    let message = info
        .payload_as_str()
        // Not UI text: the text of a crash report, which developers read.
        .unwrap_or("(a panic without a message)");
    let location = info.location().map_or_else(
        || "unknown".to_owned(),
        |l| format!("{}:{}:{}", l.file(), l.line(), l.column()),
    );
    let time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX));
    let panic = Panic::new(message, location, thread, time, Backtrace::force_capture());
    let earlier = EARLIER
        .try_with(|slot| slot.try_borrow_mut().ok().and_then(|mut slot| slot.take()))
        .ok()
        .flatten();
    let panics: Vec<&Panic> = earlier.iter().chain([&panic]).collect();
    let text = report_text(about, &panics);
    if current.id() == main {
        let name = REPORT_NAME.get_or_init(|| report_name(about.process, time, std::process::id()));
        write_report(folder, name, &text);
    } else {
        let name = report_name(about.process, time, std::process::id());
        // The folder now: the handler of the abort only writes the file.
        let _ = fs::create_dir_all(folder);
        abort::stash(&folder.join(name), text.as_bytes());
    }
    let _ = EARLIER.try_with(|slot| {
        if let Ok(mut slot) = slot.try_borrow_mut() {
            *slot = Some(panic);
        }
    });
}

/// The report of the last panic on a thread other than the main thread, and the handler of
/// `SIGABRT` that writes it if the process aborts on that thread soon after
/// ([`abort_follows`]). The runtime aborts after a panic that cannot unwind, and after a
/// panic for which it finds no frame that catches it (a thread of libdispatch: "failed to
/// initiate panic"). The handler only calls functions that are safe in a signal handler.
/// The hook cannot ask whether a panic will abort: `PanicHookInfo::can_unwind` is not stable
/// (Rust 1.97), so this handler writes the report of an abort that follows a panic on a
/// thread other than the main thread.
#[cfg(unix)]
mod abort {
    use std::cell::UnsafeCell;
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};

    use super::{BACKTRACE_LIMIT, MESSAGE_LIMIT, abort_follows};

    const PATH_LIMIT: usize = 4096;
    const TEXT_LIMIT: usize = 2 * (MESSAGE_LIMIT + BACKTRACE_LIMIT) + 8192;

    struct Stash {
        /// Taken by the one thread that reads or writes the cells.
        busy: AtomicBool,
        /// The cells hold a report.
        ready: AtomicBool,
        thread: AtomicUsize,
        at: AtomicI64,
        text_len: AtomicUsize,
        /// The path of the report, with a NUL at its end.
        path: UnsafeCell<[u8; PATH_LIMIT]>,
        text: UnsafeCell<[u8; TEXT_LIMIT]>,
    }

    // SAFETY: only the thread that holds `busy` touches the cells.
    unsafe impl Sync for Stash {}

    static STASH: Stash = Stash {
        busy: AtomicBool::new(false),
        ready: AtomicBool::new(false),
        thread: AtomicUsize::new(0),
        at: AtomicI64::new(0),
        text_len: AtomicUsize::new(0),
        path: UnsafeCell::new([0; PATH_LIMIT]),
        text: UnsafeCell::new([0; TEXT_LIMIT]),
    };

    /// The handler of `SIGABRT` before this one.
    static EARLIER: OnceLock<libc::sigaction> = OnceLock::new();

    fn take() -> bool {
        STASH
            .busy
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_ok()
    }

    fn give_back() {
        STASH.busy.store(false, Ordering::Release);
    }

    /// Copies `bytes` and a NUL into `cell`. False if they do not fit.
    fn put(cell: &mut [u8; PATH_LIMIT], bytes: &[u8]) -> bool {
        let Some(place) = cell.get_mut(..bytes.len()) else {
            return false;
        };
        place.copy_from_slice(bytes);
        match cell.get_mut(bytes.len()) {
            Some(end) => {
                *end = 0;
                true
            }
            None => false,
        }
    }

    fn monotonic_seconds() -> i64 {
        let mut now = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: `now` is a valid timespec; clock_gettime is safe in a signal handler.
        unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut now) };
        now.tv_sec
    }

    fn this_thread() -> usize {
        // SAFETY: pthread_self has no precondition.
        unsafe { libc::pthread_self() as usize }
    }

    /// Installs the handler of `SIGABRT`.
    pub fn prepare() {
        // SAFETY: a zeroed sigaction is a valid value; sigaction gets valid pointers, and the
        // handler has the form that SA_SIGINFO asks for.
        unsafe {
            let mut action: libc::sigaction = std::mem::zeroed();
            action.sa_sigaction = on_abort as *const () as libc::sighandler_t;
            action.sa_flags = libc::SA_SIGINFO;
            libc::sigemptyset(&mut action.sa_mask);
            let mut earlier: libc::sigaction = std::mem::zeroed();
            if libc::sigaction(libc::SIGABRT, &action, &mut earlier) == 0 {
                let _ = EARLIER.set(earlier);
            }
        }
    }

    /// Keeps the report `text` of a panic on this thread, for an abort that follows it.
    pub fn stash(path: &Path, text: &[u8]) {
        if !take() {
            return;
        }
        STASH.ready.store(false, Ordering::Relaxed);
        // SAFETY: this thread holds `busy`.
        let (path_cell, text_cell) = unsafe { (&mut *STASH.path.get(), &mut *STASH.text.get()) };
        if put(path_cell, path.as_os_str().as_bytes()) {
            let len = text.len().min(TEXT_LIMIT);
            if let (Some(place), Some(bytes)) = (text_cell.get_mut(..len), text.get(..len)) {
                place.copy_from_slice(bytes);
                STASH.text_len.store(len, Ordering::Relaxed);
                STASH.thread.store(this_thread(), Ordering::Relaxed);
                STASH.at.store(monotonic_seconds(), Ordering::Relaxed);
                STASH.ready.store(true, Ordering::Relaxed);
            }
        }
        give_back();
    }

    extern "C" fn on_abort(
        signal: libc::c_int,
        info: *mut libc::siginfo_t,
        context: *mut libc::c_void,
    ) {
        write_stash();
        let Some(earlier) = EARLIER.get() else {
            return;
        };
        let handler = earlier.sa_sigaction;
        if handler == libc::SIG_DFL || handler == libc::SIG_IGN {
            return;
        }
        // SAFETY: the earlier handler has the form that its flags give.
        unsafe {
            if earlier.sa_flags & libc::SA_SIGINFO != 0 {
                let handler: extern "C" fn(libc::c_int, *mut libc::siginfo_t, *mut libc::c_void) =
                    std::mem::transmute(handler);
                handler(signal, info, context);
            } else {
                let handler: extern "C" fn(libc::c_int) = std::mem::transmute(handler);
                handler(signal);
            }
        }
    }

    fn write_stash() {
        if !take() {
            return;
        }
        let follows = STASH.ready.load(Ordering::Relaxed)
            && abort_follows(
                STASH.thread.load(Ordering::Relaxed),
                STASH.at.load(Ordering::Relaxed),
                this_thread(),
                monotonic_seconds(),
            );
        if follows {
            // SAFETY: this thread holds `busy`; the path ends with a NUL; open, write, and close
            // are safe in a signal handler.
            unsafe {
                let path = &*STASH.path.get();
                let text = &*STASH.text.get();
                let len = STASH.text_len.load(Ordering::Relaxed).min(TEXT_LIMIT);
                let file = libc::open(
                    path.as_ptr().cast(),
                    libc::O_WRONLY | libc::O_CREAT | libc::O_TRUNC | libc::O_CLOEXEC,
                    0o644 as libc::c_uint,
                );
                if file >= 0 {
                    let mut written = 0;
                    while written < len {
                        let n = libc::write(file, text.as_ptr().add(written).cast(), len - written);
                        if n <= 0 {
                            break;
                        }
                        written += n as usize;
                    }
                    libc::close(file);
                }
            }
            STASH.ready.store(false, Ordering::Relaxed);
        }
        give_back();
    }
}

/// Windows: the abort of Rust uses `__fastfail`, which runs no handler. The report of a panic
/// on a thread other than the main thread goes to a pending file at once
/// (`<report>.pending`). If the process still runs [`ABORT_WINDOW`] seconds later, the panic
/// did not close it, and the file goes. A normal end of the process (`exit`, the end of
/// `main`) removes its pending files too: `atexit` runs then, and `__fastfail` skips it. At
/// the next start, a pending file of a process that no longer runs becomes its report
/// ([`promote`]).
#[cfg(windows)]
mod abort {
    use std::path::{Path, PathBuf};
    use std::sync::{Mutex, Once};
    use std::time::Duration;

    use super::{ABORT_WINDOW, PENDING, pid_of_report};

    /// The pending files of this process.
    static PENDING_FILES: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
    static AT_EXIT: Once = Once::new();

    thread_local! {
        /// The pending file of the last panic of this thread. The report of a later panic of
        /// the thread gives that panic too, so it replaces the file.
        static LAST: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
    }

    unsafe extern "C" {
        /// `atexit` of the C runtime.
        fn atexit(callback: extern "C" fn()) -> i32;
    }

    /// Removes the pending files of this process at a normal end.
    extern "C" fn remove_pending() {
        if let Ok(files) = PENDING_FILES.lock() {
            for file in files.iter() {
                let _ = std::fs::remove_file(file);
            }
        }
    }

    pub fn prepare() {
        AT_EXIT.call_once(|| {
            // SAFETY: `remove_pending` is a function without arguments that does not
            // unwind (its errors are ignored).
            unsafe {
                atexit(remove_pending);
            }
        });
    }

    pub fn stash(path: &Path, text: &[u8]) {
        prepare();
        let mut name = path.as_os_str().to_owned();
        name.push(PENDING);
        let pending = PathBuf::from(name);
        if std::fs::write(&pending, text).is_err() {
            return;
        }
        let earlier = LAST
            .try_with(|last| {
                last.try_borrow_mut()
                    .ok()
                    .and_then(|mut last| last.replace(pending.clone()))
            })
            .ok()
            .flatten();
        if let Some(earlier) = earlier.filter(|earlier| *earlier != pending) {
            let _ = std::fs::remove_file(&earlier);
        }
        if let Ok(mut files) = PENDING_FILES.lock() {
            files.push(pending.clone());
        }
        let wait = Duration::from_secs(ABORT_WINDOW.unsigned_abs() + 1);
        let _ = std::thread::Builder::new()
            .name("ryn-crash-pending".into())
            .spawn(move || {
                std::thread::sleep(wait);
                let _ = std::fs::remove_file(&pending);
            });
    }

    /// True if the process `pid` runs (`ryn_api::fs_temp::process_runs`).
    fn runs(pid: u32) -> bool {
        ryn_api::fs_temp::process_runs(pid)
    }

    /// Makes each pending file of a process that no longer runs its report.
    pub fn promote(folder: &Path) {
        let Ok(entries) = std::fs::read_dir(folder) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Some(report) = name.strip_suffix(PENDING) else {
                continue;
            };
            if pid_of_report(report).is_some_and(|pid| !runs(pid)) {
                let _ = std::fs::rename(entry.path(), folder.join(report));
            }
        }
    }
}

/// The text of a report: the process, then each panic in the order that they happened.
///
/// The process: `app` or `server`, the version and the build (`CFBundleVersion`), the
/// architecture, the system, and the load address and the UUID of the binary, for `atos`
/// (`docs/build-and-test.md`, "Crash reports"). A report of Windows gives the load address of
/// the program and the GUID of its PDB (the CodeView record of the PE image) in place of the
/// UUID. Each panic: the time, the thread, the location (`file:line:column`), the message, and
/// the backtrace, cut after [`BACKTRACE_LIMIT`] bytes ([`bounded`]). If the thread panicked
/// before (a panic that cannot unwind follows the first panic on the same thread), the report
/// gives both panics, the first one first.
pub(crate) fn report_text(about: &About, panics: &[&Panic]) -> String {
    let mut text = String::new();
    let _ = write_about(&mut text, about);
    for panic in panics {
        let _ = write_panic(&mut text, panic);
    }
    text
}

// Not UI text: the text of a crash report, which developers read.
fn write_about(text: &mut String, about: &About) -> fmt::Result {
    writeln!(text, "Readwyn closed unexpectedly.")?;
    writeln!(text)?;
    writeln!(text, "Process: {}", about.process)?;
    match &about.build {
        Some(build) => writeln!(text, "Version: {} ({build})", about.version)?,
        None => writeln!(text, "Version: {}", about.version)?,
    }
    writeln!(text, "Architecture: {}", std::env::consts::ARCH)?;
    writeln!(text, "System: {}", std::env::consts::OS)?;
    match about.image {
        Some(image) => writeln!(text, "Load address: {:#x}", image.load_address)?,
        None => writeln!(text, "Load address: unknown")?,
    }
    match about.image.and_then(|image| image.uuid) {
        Some(uuid) => writeln!(text, "UUID: {}", uuid_text(&uuid))?,
        None => writeln!(text, "UUID: unknown")?,
    }
    Ok(())
}

// Not UI text: the text of a crash report, which developers read.
fn write_panic(text: &mut String, panic: &Panic) -> fmt::Result {
    writeln!(text)?;
    writeln!(text, "Time: {}", utc(panic.time))?;
    writeln!(text, "Thread: {}", panic.thread)?;
    writeln!(text, "Location: {}", panic.location)?;
    writeln!(text, "Message: {}", panic.message)?;
    writeln!(text, "Backtrace:")?;
    // The alternate form gives the address of each frame, for `atos`.
    let frames = format_args!("{:#}", panic.backtrace);
    writeln!(text, "{}", bounded(&frames, BACKTRACE_LIMIT))
}

/// `0B1F2A3B-4C5D-6E7F-8091-A2B3C4D5E6F7`, as `dwarfdump --uuid` prints it.
fn uuid_text(uuid: &[u8; 16]) -> String {
    let mut text = String::with_capacity(36);
    for (i, byte) in uuid.iter().enumerate() {
        if matches!(i, 4 | 6 | 8 | 10) {
            text.push('-');
        }
        let _ = write!(text, "{byte:02X}");
    }
    text
}

/// `2026-11-17T12:00:00Z`.
fn utc(seconds: i64) -> String {
    let time = ryn_api::Timestamp(seconds.saturating_mul(1000)).to_datetime();
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        time.year(),
        u8::from(time.month()),
        time.day(),
        time.hour(),
        time.minute(),
        time.second()
    )
}

/// The text of `value`, cut after at most `limit` bytes at a character boundary. A cut
/// text ends with `[cut]` on its own line. The text never holds more than `limit` bytes of
/// `value`, however long the text of `value` is.
pub(crate) fn bounded(value: &dyn fmt::Display, limit: usize) -> String {
    let mut out = Bounded {
        text: String::new(),
        limit,
        cut: false,
    };
    let _ = write!(out, "{value}");
    if out.cut {
        out.text.push_str(CUT);
    }
    out.text
}

struct Bounded {
    text: String,
    limit: usize,
    cut: bool,
}

impl fmt::Write for Bounded {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let room = self.limit.saturating_sub(self.text.len());
        if s.len() <= room {
            self.text.push_str(s);
            return Ok(());
        }
        let mut end = room;
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        self.text.push_str(s.get(..end).unwrap_or_default());
        self.cut = true;
        // The error stops the formatting of the rest.
        Err(fmt::Error)
    }
}

/// `readwyn-2026-11-17-120000-app-4321.txt`: the UTC time of the panic, the process, and
/// its ID. The names sort by time.
pub(crate) fn report_name(process: &str, time: i64, pid: u32) -> String {
    let time = ryn_api::Timestamp(time.saturating_mul(1000)).to_datetime();
    format!(
        "{PREFIX}{:04}-{:02}-{:02}-{:02}{:02}{:02}-{process}-{pid}{SUFFIX}",
        time.year(),
        u8::from(time.month()),
        time.day(),
        time.hour(),
        time.minute(),
        time.second()
    )
}

/// The process ID in the name of a report (`report_name`).
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
fn pid_of_report(name: &str) -> Option<u32> {
    if !is_report_name(name) {
        return None;
    }
    let stem = name.strip_suffix(SUFFIX)?;
    stem.rsplit_once('-')?.1.parse().ok()
}

pub(crate) fn is_report_name(name: &str) -> bool {
    name.starts_with(PREFIX) && name.ends_with(SUFFIX) && name.len() > PREFIX.len() + 17
}

/// Writes the report `name` into `folder`, and makes the folder if it is missing. A failure
/// writes nothing: the hook has no place to tell it.
pub(crate) fn write_report(folder: &Path, name: &str, text: &str) {
    let _ = fs::create_dir_all(folder);
    let _ = fs::write(folder.join(name), text);
}

/// The names of the reports in `folder`, oldest first.
fn report_names(folder: &Path) -> ApiResult<Vec<String>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(ryn_host::config::io_error(folder, error)),
    };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| is_report_name(name))
        .collect();
    names.sort();
    Ok(names)
}

fn dismissed(folder: &Path) -> String {
    fs::read_to_string(folder.join(DISMISSED))
        .map(|text| text.trim().to_owned())
        .unwrap_or_default()
}

/// The name in the file `dismissed`, for a change of the file. A missing file in a folder
/// that is there gives no name. A file that does not read gives the error of its fault: a
/// dismissal must not replace a name that it did not read.
fn dismissed_for_change(folder: &Path) -> ApiResult<String> {
    let file = folder.join(DISMISSED);
    match fs::read_to_string(&file) {
        Ok(text) => Ok(text.trim().to_owned()),
        Err(error) => match ryn_host::config::unread_fault(&file, &error) {
            None => Ok(String::new()),
            Some(fault) => Err(fault.error()),
        },
    }
}

/// The newest report, if it is newer than the report that the user dismissed last: its name
/// sorts after the name in the file `dismissed` ([`report_name`]).
pub fn pending(paths: &Paths) -> ApiResult<Option<CrashReport>> {
    let folder = paths.crash_reports_folder();
    let Some(newest) = report_names(&folder)?.pop() else {
        return Ok(None);
    };
    Ok((newest > dismissed(&folder)).then(|| CrashReport {
        path: folder.join(newest),
    }))
}

/// "Dismiss": `report` and every earlier report do not show again. Keeps the
/// [`KEPT_REPORTS`] newest reports and deletes the others.
///
/// The dismissal is all or nothing. The file `dismissed` reaches the disk first: if its
/// write fails, the step fails and no report goes. Then the old reports go. A removal that
/// stops (a power loss, a folder without access) leaves the newest report dismissed with
/// more than [`KEPT_REPORTS`] reports: the next start finishes it ([`finish_dismissal`]).
pub fn dismiss(paths: &Paths, report: &CrashReport) -> ApiResult<()> {
    let folder = paths.crash_reports_folder();
    let name = report
        .path
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| is_report_name(name) && report.path.parent() == Some(folder.as_path()))
        // Not UI text: an error for developers: the app names only a report of the list.
        .ok_or_else(|| ApiError::new(ErrorKind::Invalid, "This is not a crash report."))?;
    if name > dismissed_for_change(&folder)?.as_str() {
        ryn_host::config::replace_file(&folder.join(DISMISSED), name.as_bytes())?;
    }
    remove_old_reports(&folder, &report_names(&folder)?);
    Ok(())
}

/// Finishes a dismissal whose removal of the old reports stopped: if no report is pending
/// and the folder holds more than [`KEPT_REPORTS`] reports, the oldest go. Only a stopped
/// dismissal leaves this state: a dismissal keeps at most [`KEPT_REPORTS`] reports, and a
/// new report after it is newer than the dismissed one, so it is pending. The start of the
/// core (`Core::new`) calls this. Errors are left: the next start or the next dismissal
/// tries again.
pub fn finish_dismissal(folder: &Path) {
    let Ok(names) = report_names(folder) else {
        return;
    };
    let Some(newest) = names.last() else {
        return;
    };
    if names.len() > KEPT_REPORTS && *newest <= dismissed(folder) {
        remove_old_reports(folder, &names);
    }
}

/// Removes the reports of `names` (oldest first) before the [`KEPT_REPORTS`] newest. A
/// report that stays goes at the next start or the next dismissal.
fn remove_old_reports(folder: &Path, names: &[String]) {
    let old = names.len().saturating_sub(KEPT_REPORTS);
    for name in names.iter().take(old) {
        if ryn_api::fs_temp::remove(&folder.join(name)).is_err() {
            // The folder does not take changes now: the other removals would fail too.
            break;
        }
    }
}

/// The main binary of this process in memory: image 0 of dyld.
#[cfg(target_os = "macos")]
pub fn main_image() -> Option<Image> {
    /// `struct mach_header_64` of `<mach-o/loader.h>`.
    #[repr(C)]
    struct MachHeader64 {
        magic: u32,
        _cputype: i32,
        _cpusubtype: i32,
        _filetype: u32,
        ncmds: u32,
        sizeofcmds: u32,
        _flags: u32,
        _reserved: u32,
    }
    /// `struct load_command`.
    #[repr(C)]
    struct LoadCommand {
        cmd: u32,
        cmdsize: u32,
    }
    const MH_MAGIC_64: u32 = 0xfeed_facf;
    const LC_UUID: u32 = 0x1b;
    unsafe extern "C" {
        fn _dyld_get_image_header(image_index: u32) -> *const MachHeader64;
    }
    // SAFETY: dyld gives the header of a loaded image, or null. The header of image 0 stays
    // mapped for the life of the process. Its load commands follow it, `sizeofcmds` bytes
    // in all, and each command gives its own size: the loop reads only inside them.
    unsafe {
        let header = _dyld_get_image_header(0);
        if header.is_null() {
            return None;
        }
        let load_address = header as u64;
        let fields = header.read_unaligned();
        if fields.magic != MH_MAGIC_64 {
            return Some(Image {
                load_address,
                uuid: None,
            });
        }
        let commands = header.cast::<u8>().add(std::mem::size_of::<MachHeader64>());
        let size = fields.sizeofcmds as usize;
        let mut offset = 0usize;
        let mut uuid = None;
        for _ in 0..fields.ncmds {
            if size - offset < std::mem::size_of::<LoadCommand>() {
                break;
            }
            let command = commands.add(offset);
            let load = command.cast::<LoadCommand>().read_unaligned();
            let length = load.cmdsize as usize;
            if length < std::mem::size_of::<LoadCommand>() || size - offset < length {
                break;
            }
            if load.cmd == LC_UUID && length >= 24 {
                uuid = Some(command.add(8).cast::<[u8; 16]>().read_unaligned());
                break;
            }
            offset += length;
        }
        Some(Image { load_address, uuid })
    }
}

/// No load address on Linux: the packages keep the symbols in the binary.
#[cfg(not(any(target_os = "macos", windows)))]
pub fn main_image() -> Option<Image> {
    None
}

/// The main binary of this process in memory on Windows: its base address, and the GUID of
/// its PDB (the CodeView record of its debug directory), as `symchk` and the symbol
/// servers name the PDB.
#[cfg(windows)]
pub fn main_image() -> Option<Image> {
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    // SAFETY: the handle of the main module stays valid for the life of the process.
    let base = unsafe { GetModuleHandleW(None) }
        .ok()?
        .0
        .cast::<u8>()
        .cast_const();
    // SAFETY: the headers of a loaded image are mapped; `SizeOfImage` (offset 56 of the
    // optional header) bytes from the base are the mapped image.
    let image = unsafe {
        let lfanew = base.add(0x3c).cast::<u32>().read_unaligned() as usize;
        let size = base.add(lfanew + 24 + 56).cast::<u32>().read_unaligned() as usize;
        std::slice::from_raw_parts(base, size)
    };
    Some(Image {
        load_address: base as u64,
        uuid: pe_codeview_guid(image),
    })
}

/// The GUID of the CodeView record (`RSDS`) of a PE32+ image as it lies in memory (the
/// offsets are relative virtual addresses), in the byte order of its text form.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
fn pe_codeview_guid(image: &[u8]) -> Option<[u8; 16]> {
    let u16_at = |at: usize| Some(u16::from_le_bytes(image.get(at..at + 2)?.try_into().ok()?));
    let u32_at = |at: usize| Some(u32::from_le_bytes(image.get(at..at + 4)?.try_into().ok()?));
    let nt = u32_at(0x3c)? as usize;
    if u32_at(nt)? != 0x0000_4550 {
        return None;
    }
    let optional = nt + 24;
    // PE32+: the data directories start at offset 112; the debug directory is the 7th.
    if u16_at(optional)? != 0x20b {
        return None;
    }
    let debug = optional + 112 + 6 * 8;
    let (start, size) = (u32_at(debug)? as usize, u32_at(debug + 4)? as usize);
    for entry in (start..start.checked_add(size)?)
        .step_by(28)
        .take(size / 28)
    {
        // IMAGE_DEBUG_TYPE_CODEVIEW.
        if u32_at(entry + 12)? != 2 {
            continue;
        }
        let record = u32_at(entry + 20)? as usize;
        if image.get(record..record + 4)? != b"RSDS" {
            continue;
        }
        let raw: [u8; 16] = image.get(record + 4..record + 20)?.try_into().ok()?;
        // A GUID keeps its first three fields little-endian.
        let mut guid = raw;
        guid[0..4].reverse();
        guid[4..6].reverse();
        guid[6..8].reverse();
        return Some(guid);
    }
    None
}

#[cfg(test)]
#[path = "crash_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "crash_windows_tests.rs"]
mod crash_windows_tests;

#[cfg(test)]
#[path = "crash_dismissal_tests.rs"]
mod crash_dismissal_tests;
