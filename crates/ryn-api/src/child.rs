//! One thread writes the input and one reads each output: a large input would else fill both pipes
//! and block the program and the caller. The caller waits for the outputs only until the deadline:
//! a grandchild can keep a pipe open.

use std::fmt;
use std::io::{self, Read, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

const POLL: Duration = Duration::from_millis(10);

#[derive(Debug, Clone)]
pub struct Finished {
    pub status: ExitStatus,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

#[derive(Debug)]
pub enum ChildError {
    NotStarted(io::Error),
    TimedOut(Duration),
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

/// Linux adds " (deleted)" to the path of `current_exe` and `/proc/PID/exe` after a new package
/// replaced the file.
pub fn executable(path: &Path) -> PathBuf {
    path.to_str()
        .and_then(|text| text.strip_suffix(" (deleted)"))
        .map_or_else(|| path.to_owned(), PathBuf::from)
}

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
            stop(&mut child);
            return Err(ChildError::TimedOut(deadline));
        }
        thread::sleep(POLL.min(left));
    };
    let stdout = receive(pipes.stdout, start, deadline)?;
    let stderr = receive(pipes.stderr, start, deadline)?;
    // Do not wait for the writer: it can wait on a grandchild that holds the input.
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

type Pipe<T> = Receiver<io::Result<T>>;

struct Pipes {
    writer: Option<Pipe<()>>,
    stdout: Option<Pipe<Vec<u8>>>,
    stderr: Option<Pipe<Vec<u8>>>,
}

fn start_pipes(child: &mut Child, input: Option<&[u8]>) -> io::Result<Pipes> {
    let writer = match (child.stdin.take(), input) {
        (Some(mut stdin), Some(input)) => {
            let input = input.to_vec();
            Some(background(move || match stdin.write_all(&input) {
                Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
                other => other,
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

fn reader(mut pipe: impl Read + Send + 'static) -> io::Result<Pipe<Vec<u8>>> {
    background(move || {
        let mut out = Vec::new();
        pipe.read_to_end(&mut out).map(|_| out)
    })
}

fn background<T: Send + 'static>(
    work: impl FnOnce() -> io::Result<T> + Send + 'static,
) -> io::Result<Pipe<T>> {
    let (send, receive) = mpsc::channel();
    let _thread = thread::Builder::new().spawn(move || {
        let _ = send.send(work());
    })?;
    Ok(receive)
}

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

fn stop(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(test)]
#[path = "child_tests.rs"]
mod tests;
