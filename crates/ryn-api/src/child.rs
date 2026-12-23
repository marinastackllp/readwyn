//! Child programs with a deadline.
//!
//! A system program can hang: an eject waits for a lost device, a speech program loops on
//! a strange input. [`run`] starts the program, gives it its input, reads its outputs, and
//! kills it at its deadline, so that the caller gets an error and never waits for ever.
//!
//! - One thread writes the input and one thread reads each output to its end, so that a
//!   large input cannot fill both pipes and block the program and the caller.
//! - The caller waits for the outputs only for the time that is left: a grandchild that
//!   keeps a pipe open cannot hold the caller past the deadline either.

use std::fmt;
use std::io::{self, Read, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

/// The pause between two checks whether the program ended.
const POLL: Duration = Duration::from_millis(10);

/// A program that ended before its deadline: its status and its two outputs.
#[derive(Debug, Clone)]
pub struct Finished {
    pub status: ExitStatus,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// Why [`run`] has no [`Finished`] program.
#[derive(Debug)]
pub enum ChildError {
    /// The program did not start: the error of the system.
    NotStarted(io::Error),
    /// The program did not end before the deadline, and was killed.
    TimedOut(Duration),
    /// A pipe or a thread of the program failed.
    Io(io::Error),
}

impl fmt::Display for ChildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // Not UI text: an error of a system program, for developers.
            ChildError::NotStarted(e) => write!(f, "the program does not start: {e}"),
            ChildError::TimedOut(deadline) => {
                // Not UI text: an error of a system program, for developers.
                write!(f, "the program did not end in {} ms", deadline.as_millis())
            }
            ChildError::Io(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for ChildError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ChildError::NotStarted(e) | ChildError::Io(e) => Some(e),
            ChildError::TimedOut(_) => None,
        }
    }
}

/// The path of a program from `current_exe` or `/proc/PID/exe`, to start it again: without the
/// mark " (deleted)" that Linux adds after a new package replaced the file.
pub fn executable(path: &Path) -> PathBuf {
    path.to_str()
        .and_then(|text| text.strip_suffix(" (deleted)"))
        .map_or_else(|| path.to_owned(), PathBuf::from)
}

/// Runs `command` with `input` on its standard input (none if `None`), and returns its
/// status and outputs. If the program does not end within `deadline`, the program is
/// killed and the result is [`ChildError::TimedOut`].
pub fn run(
    command: &mut Command,
    input: Option<&[u8]>,
    deadline: Duration,
) -> Result<Finished, ChildError> {
    let start = Instant::now();
    let stdin = if input.is_some() {
        Stdio::piped()
    } else {
        Stdio::null()
    };
    let mut child = command
        .stdin(stdin)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(ChildError::NotStarted)?;
    let pipes = match start_pipes(&mut child, input) {
        Ok(pipes) => pipes,
        Err(e) => {
            stop(&mut child);
            return Err(ChildError::Io(e));
        }
    };
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(e) => {
                stop(&mut child);
                return Err(ChildError::Io(e));
            }
        }
        let left = deadline.saturating_sub(start.elapsed());
        if left.is_zero() {
            // The reader threads end when the last holder of the pipes ends: they are not
            // joined.
            stop(&mut child);
            return Err(ChildError::TimedOut(deadline));
        }
        thread::sleep(POLL.min(left));
    };
    let stdout = receive(pipes.stdout, start, deadline)?;
    let stderr = receive(pipes.stderr, start, deadline)?;
    // The program ended and closed its outputs. The writer has ended, or it waits on a
    // grandchild that holds the input: only a finished write with an error counts.
    if let Some(writer) = pipes.writer {
        match writer.try_recv() {
            Ok(Err(e)) => return Err(ChildError::Io(e)),
            Ok(Ok(())) | Err(TryRecvError::Empty | TryRecvError::Disconnected) => {}
        }
    }
    Ok(Finished {
        status,
        stdout,
        stderr,
    })
}

/// The result of a writer or a reader thread.
type Pipe<T> = Receiver<io::Result<T>>;

/// The threads of the pipes of a program.
struct Pipes {
    /// The writer of the input, if the program has one.
    writer: Option<Pipe<()>>,
    stdout: Option<Pipe<Vec<u8>>>,
    stderr: Option<Pipe<Vec<u8>>>,
}

/// Starts the writer of the input (if any) and the readers of the two outputs.
fn start_pipes(child: &mut Child, input: Option<&[u8]>) -> io::Result<Pipes> {
    let writer = match (child.stdin.take(), input) {
        (Some(mut stdin), Some(input)) => {
            let input = input.to_vec();
            Some(background(move || {
                // Dropping `stdin` at the end closes it: the program reads the end of its
                // input. A broken pipe is not an error: the program may stop reading.
                match stdin.write_all(&input) {
                    Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
                    other => other,
                }
            })?)
        }
        _ => None,
    };
    let stdout = child.stdout.take().map(reader).transpose()?;
    let stderr = child.stderr.take().map(reader).transpose()?;
    Ok(Pipes {
        writer,
        stdout,
        stderr,
    })
}

/// Reads `pipe` to its end on a thread of its own.
fn reader(mut pipe: impl Read + Send + 'static) -> io::Result<Pipe<Vec<u8>>> {
    background(move || {
        let mut out = Vec::new();
        pipe.read_to_end(&mut out).map(|_| out)
    })
}

/// Runs `work` on a new thread, and gives its result over a channel.
fn background<T: Send + 'static>(
    work: impl FnOnce() -> io::Result<T> + Send + 'static,
) -> io::Result<Pipe<T>> {
    let (send, receive) = mpsc::channel();
    // The thread is not joined: it ends when its work ends.
    let _thread = thread::Builder::new().spawn(move || {
        // The caller may have stopped waiting: then nobody receives the result.
        let _ = send.send(work());
    })?;
    Ok(receive)
}

/// The whole output of a reader, if it comes before the deadline.
fn receive(
    output: Option<Pipe<Vec<u8>>>,
    start: Instant,
    deadline: Duration,
) -> Result<Vec<u8>, ChildError> {
    let Some(output) = output else {
        return Ok(Vec::new());
    };
    match output.recv_timeout(deadline.saturating_sub(start.elapsed())) {
        Ok(result) => result.map_err(ChildError::Io),
        Err(RecvTimeoutError::Timeout) => Err(ChildError::TimedOut(deadline)),
        Err(RecvTimeoutError::Disconnected) => {
            // Not UI text: an error of a system program, for developers.
            let error = io::Error::other("the reader of an output stopped");
            Err(ChildError::Io(error))
        }
    }
}

/// Kills the program and reaps it. The program may have ended just now: the errors do not
/// count.
fn stop(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(test)]
#[path = "child_tests.rs"]
mod tests;
