//! usvg has no limit for its conversion: a few kilobytes of references, or of styles, can take
//! hours or all memory. So the program converts each SVG image in a process of its own, which ends
//! at a limit of time or of memory. A program that did not call [`start`] converts in itself.

use std::ffi::{OsStr, OsString};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use parking_lot::Mutex;

use super::{Converted, MAX_SVG_BYTES, SvgRefusal};

pub const ARG: &str = "--svg-images";

/// On macOS, a program with the App Sandbox cannot start itself: the bundle has this helper.
#[cfg(any(target_os = "macos", test))]
const HELPER: &str = "readwyn-images";

const TIME_LIMIT: Duration = Duration::from_secs(10);
/// The layers of a drawing take 256 MiB of it at most.
const MEMORY_LIMIT: u64 = 512 << 20;

/// The process waits this long for the next image. Its start costs more than most images.
const IDLE: Duration = Duration::from_secs(60);

/// The window converts and draws the image again, and the threads of GPUI on macOS have 512 KB: an
/// image that needs more stack ends this process, not the app. A debug build needs more.
const STACK_BYTES: usize = if cfg!(debug_assertions) {
    8 << 20
} else {
    384 << 10
};

const WATCH: Duration = Duration::from_millis(5);

/// A longer answer is an error of the process, and the image is missing. A PNG of a cover can be a
/// little larger than its pixels, which are 16 MiB.
const MAX_ANSWER_BYTES: u64 = 32 << 20;

#[derive(Debug, Clone, Copy)]
pub(super) enum Purpose {
    Check,
    BookImage,
    Cover,
}

struct Settings {
    program: PathBuf,
    time: Duration,
}

static SETTINGS: OnceLock<Settings> = OnceLock::new();
static IDLE_WORKER: Mutex<Option<Worker>> = Mutex::new(None);

/// The first call of `main`: in the process for the images it does not return.
pub fn start(args: &[OsString]) {
    if args.get(1).is_some_and(|arg| arg == OsStr::new(ARG)) {
        serve();
    }
    // An empty path starts no process: the images are missing, and nothing converts without limits.
    convert_in(this_program().unwrap_or_default(), TIME_LIMIT);
}

/// Only the first call counts.
pub fn convert_in(program: PathBuf, time: Duration) {
    let _ = SETTINGS.set(Settings { program, time });
}

#[cfg(target_os = "linux")]
fn this_program() -> io::Result<PathBuf> {
    // Not `current_exe`: this link stays correct after a new package replaced the file.
    Ok(PathBuf::from("/proc/self/exe"))
}

#[cfg(target_os = "macos")]
fn this_program() -> io::Result<PathBuf> {
    // `current_exe` gives the link that started the program.
    let program = std::env::current_exe()?.canonicalize()?;
    Ok(helper_of(&program).unwrap_or(program))
}

#[cfg(windows)]
fn this_program() -> io::Result<PathBuf> {
    std::env::current_exe()
}

#[cfg(any(target_os = "macos", test))]
fn helper_of(program: &Path) -> Option<PathBuf> {
    let helper = program.parent()?.parent()?.join("Helpers").join(HELPER);
    helper.is_file().then_some(helper)
}

pub(super) fn convert(
    purpose: Purpose,
    bytes: &[u8],
    max_pixels: u64,
) -> Result<Converted, SvgRefusal> {
    let Some(settings) = SETTINGS.get() else {
        return converted(purpose, bytes, max_pixels);
    };
    if bytes.len() as u64 > MAX_SVG_BYTES {
        return Err(SvgRefusal::TooComplex);
    }
    let idle = IDLE_WORKER.lock().take().filter(Worker::runs);
    let worker = match idle {
        Some(worker) => worker,
        None => Worker::start(&settings.program).map_err(|e| {
            log::warn!("the process for the SVG images does not start: {e}");
            SvgRefusal::TooComplex
        })?,
    };
    let Some(answer) = worker.ask(request(purpose, bytes, max_pixels), settings.time) else {
        log::warn!("the process for the SVG images stopped at an image");
        worker.stop();
        return Err(SvgRefusal::TooComplex);
    };
    let mut idle = IDLE_WORKER.lock();
    if idle.is_none() {
        *idle = Some(worker);
    }
    answer
}

type Answer = Result<Converted, SvgRefusal>;

struct Worker {
    child: Arc<Mutex<Child>>,
    requests: Sender<Vec<u8>>,
    answers: Receiver<Answer>,
}

impl Worker {
    fn start(program: &Path) -> io::Result<Self> {
        let mut command = Command::new(program);
        command
            .arg(ARG)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            // CREATE_NO_WINDOW: else a console window of `ryn-server` flashes.
            std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
        }
        let mut child = command.spawn()?;
        let pipes = child.stdin.take().zip(child.stdout.take());
        let child = Arc::new(Mutex::new(child));
        let (requests, received) = mpsc::channel();
        let (send, answers) = mpsc::channel();
        let worker = Self {
            child: child.clone(),
            requests,
            answers,
        };
        let talk = thread::Builder::new().spawn(move || {
            if let Some((stdin, stdout)) = pipes {
                exchange_all(&child, stdin, stdout, &received, &send);
            }
            let mut child = child.lock();
            let _ = child.kill();
            let _ = child.wait();
        });
        if let Err(e) = talk {
            worker.stop();
            let _ = worker.child.lock().wait();
            return Err(e);
        }
        Ok(worker)
    }

    fn runs(&self) -> bool {
        matches!(self.child.lock().try_wait(), Ok(None))
    }

    /// `None`: the process ended, or the time is over.
    fn ask(&self, request: Vec<u8>, time: Duration) -> Option<Answer> {
        self.requests.send(request).ok()?;
        self.answers.recv_timeout(time).ok()
    }

    fn stop(&self) {
        let _ = self.child.lock().kill();
    }
}

fn exchange_all(
    child: &Arc<Mutex<Child>>,
    mut stdin: impl Write,
    mut stdout: impl Read,
    requests: &Receiver<Vec<u8>>,
    answers: &Sender<Answer>,
) {
    loop {
        match requests.recv_timeout(IDLE) {
            Ok(request) => {
                let written = stdin.write_all(&request).and_then(|()| stdin.flush());
                let Ok(answer) = written.and_then(|()| read_answer(&mut stdout)) else {
                    return;
                };
                if answers.send(answer).is_err() {
                    return;
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                // Under the lock, so that no caller takes the worker while it ends.
                let mut idle = IDLE_WORKER.lock();
                if idle
                    .as_ref()
                    .is_some_and(|worker| Arc::ptr_eq(&worker.child, child))
                {
                    *idle = None;
                    return;
                }
            }
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

fn request(purpose: Purpose, bytes: &[u8], max_pixels: u64) -> Vec<u8> {
    let mut request = Vec::with_capacity(bytes.len() + 17);
    request.push(match purpose {
        Purpose::Check => 0,
        Purpose::BookImage => 1,
        Purpose::Cover => 2,
    });
    request.extend(max_pixels.to_le_bytes());
    request.extend((bytes.len() as u64).to_le_bytes());
    request.extend(bytes);
    request
}

fn read_request(from: &mut impl Read) -> io::Result<(Purpose, Vec<u8>, u64)> {
    let purpose = match read_array::<1>(from)? {
        [0] => Purpose::Check,
        [1] => Purpose::BookImage,
        [2] => Purpose::Cover,
        _ => return Err(io::ErrorKind::InvalidData.into()),
    };
    let max_pixels = u64::from_le_bytes(read_array(from)?);
    let bytes = read_bytes(from, MAX_SVG_BYTES)?;
    Ok((purpose, bytes, max_pixels))
}

fn write_answer(to: &mut impl Write, answer: &Answer) -> io::Result<()> {
    let (code, (width, height), bytes) = match answer {
        Ok((bytes, size)) => (0, *size, bytes.as_slice()),
        Err(SvgRefusal::NotSvg) => (1, (0, 0), [].as_slice()),
        Err(SvgRefusal::TooLarge { width, height }) => (2, (*width, *height), [].as_slice()),
        Err(SvgRefusal::TooComplex) => (3, (0, 0), [].as_slice()),
        Err(SvgRefusal::NamesFiles) => (4, (0, 0), [].as_slice()),
        Err(SvgRefusal::NoFont) => (5, (0, 0), [].as_slice()),
    };
    to.write_all(&[code])?;
    to.write_all(&width.to_le_bytes())?;
    to.write_all(&height.to_le_bytes())?;
    to.write_all(&(bytes.len() as u64).to_le_bytes())?;
    to.write_all(bytes)?;
    to.flush()
}

fn read_answer(from: &mut impl Read) -> io::Result<Answer> {
    let [code] = read_array(from)?;
    let width = u32::from_le_bytes(read_array(from)?);
    let height = u32::from_le_bytes(read_array(from)?);
    let bytes = read_bytes(from, MAX_ANSWER_BYTES)?;
    Ok(match code {
        0 => Ok((bytes, (width, height))),
        1 => Err(SvgRefusal::NotSvg),
        2 => Err(SvgRefusal::TooLarge { width, height }),
        3 => Err(SvgRefusal::TooComplex),
        4 => Err(SvgRefusal::NamesFiles),
        5 => Err(SvgRefusal::NoFont),
        _ => return Err(io::ErrorKind::InvalidData.into()),
    })
}

fn read_array<const N: usize>(from: &mut impl Read) -> io::Result<[u8; N]> {
    let mut array = [0; N];
    from.read_exact(&mut array)?;
    Ok(array)
}

fn read_bytes(from: &mut impl Read, limit: u64) -> io::Result<Vec<u8>> {
    let length = u64::from_le_bytes(read_array(from)?);
    if length > limit {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut bytes = Vec::new();
    from.take(length).read_to_end(&mut bytes)?;
    if bytes.len() as u64 != length {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(bytes)
}

fn converted(purpose: Purpose, bytes: &[u8], max_pixels: u64) -> Answer {
    let load = super::system_fonts;
    match purpose {
        Purpose::Check => {
            super::size_in_window(bytes, max_pixels, load).map(|size| (Vec::new(), size))
        }
        Purpose::BookImage => super::shrunk_svg(bytes, max_pixels, load),
        Purpose::Cover => super::cover_png(bytes, max_pixels, load),
    }
}

pub fn serve() -> ! {
    prevent_crash_reports();
    let (states, changes) = mpsc::channel();
    let thread = thread::Builder::new().stack_size(STACK_BYTES);
    if thread.spawn(move || answer_all(&states)).is_ok() {
        watch(&changes);
    }
    std::process::exit(1)
}

/// An image that overflows the stack is a crash for the system, which can show it to the person.
/// macOS does so only for an app.
fn prevent_crash_reports() {
    // SAFETY: the calls change only the flags of this process.
    #[cfg(target_os = "linux")]
    unsafe {
        libc::prctl(libc::PR_SET_DUMPABLE, 0);
    }
    #[cfg(windows)]
    unsafe {
        use windows::Win32::System::Diagnostics::Debug as debug;
        debug::SetErrorMode(debug::SEM_FAILCRITICALERRORS | debug::SEM_NOGPFAULTERRORBOX);
    }
}

/// Sends `true` at the start of a conversion, and `false` at its end.
fn answer_all(states: &Sender<bool>) {
    let (mut requests, mut answers) = (io::stdin().lock(), io::stdout().lock());
    while let Ok((purpose, bytes, max_pixels)) = read_request(&mut requests) {
        if states.send(true).is_err() {
            return;
        }
        let answer = converted(purpose, &bytes, max_pixels);
        if states.send(false).is_err() || write_answer(&mut answers, &answer).is_err() {
            return;
        }
    }
}

/// Returns when a conversion is over a limit, or when no request can follow. The caller stops the
/// process earlier than the limit of time here, which is for a process whose caller crashed.
fn watch(changes: &Receiver<bool>) {
    while let Ok(converts) = changes.recv() {
        if !converts {
            continue;
        }
        let start = Instant::now();
        loop {
            match changes.recv_timeout(WATCH) {
                Ok(_) => break,
                Err(RecvTimeoutError::Disconnected) => return,
                Err(RecvTimeoutError::Timeout) => {}
            }
            let fits = own_memory().is_some_and(|bytes| bytes <= MEMORY_LIMIT);
            if !fits || start.elapsed() > 2 * TIME_LIMIT {
                return;
            }
        }
    }
}

/// Without the pages of files, such as the fonts.
#[cfg(target_os = "linux")]
fn own_memory() -> Option<u64> {
    let statm = std::fs::read_to_string("/proc/self/statm").ok()?;
    let mut pages = statm.split(' ').skip(1).map(str::parse::<u64>);
    let (resident, shared) = (pages.next()?.ok()?, pages.next()?.ok()?);
    // SAFETY: `sysconf` reads no memory of the caller.
    let page = u64::try_from(unsafe { libc::sysconf(libc::_SC_PAGESIZE) }).ok()?;
    Some(resident.saturating_sub(shared).saturating_mul(page))
}

#[cfg(target_os = "macos")]
fn own_memory() -> Option<u64> {
    // SAFETY: the call fills the structure of the version that it gets, and zeros are valid in it.
    unsafe {
        let mut info: libc::rusage_info_v2 = std::mem::zeroed();
        let result = libc::proc_pid_rusage(
            libc::getpid(),
            libc::RUSAGE_INFO_V2,
            (&raw mut info).cast::<libc::rusage_info_t>(),
        );
        (result == 0).then_some(info.ri_phys_footprint)
    }
}

#[cfg(windows)]
fn own_memory() -> Option<u64> {
    use windows::Win32::System::ProcessStatus::{
        GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
    };
    use windows::Win32::System::Threading::GetCurrentProcess;
    let mut counters = PROCESS_MEMORY_COUNTERS_EX::default();
    let size = u32::try_from(size_of::<PROCESS_MEMORY_COUNTERS_EX>()).ok()?;
    let to = (&raw mut counters).cast::<PROCESS_MEMORY_COUNTERS>();
    // SAFETY: `to` points to a structure of `size` bytes, which the call fills.
    unsafe { GetProcessMemoryInfo(GetCurrentProcess(), to, size) }.ok()?;
    Some(counters.PrivateUsage as u64)
}

#[cfg(test)]
#[path = "process_tests.rs"]
mod tests;
